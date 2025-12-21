use crate::types::{PostTemplate, TemplateVariables};
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::store::{post_templates, channels};
use crate::services::template_engine;
use crate::use_cases::posts::PostFormData;
use crate::utils::timestamp;

/// Request for creating a template
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub caption: String,
    pub platform_captions: std::collections::HashMap<String, String>, // Platform-specific captions
    pub tags: Option<String>, // Comma-separated
    pub location: Option<String>,
    pub default_channels: Vec<String>,
}

/// Request for applying a template
pub struct ApplyTemplateRequest {
    pub template_id: String,
    pub variables: Option<TemplateVariables>, // Optional overrides
    pub selected_channels: Option<Vec<String>>, // Optional channel IDs to determine platform-specific caption
}

/// Result of applying a template
pub struct ApplyTemplateResult {
    pub form_data: PostFormData,
}

/// Parse tags from comma-separated string
fn parse_tags(tags_str: Option<&String>) -> Vec<String> {
    tags_str
        .map(|s| s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect())
        .unwrap_or_default()
}

/// Create a new post template
pub async fn create_template(
    context: HandlerContext,
    request: CreateTemplateRequest,
) -> Result<String, AppError> {
    // Validate name
    if request.name.trim().is_empty() {
        return Err(AppError::validation("Template name is required"));
    }

    // Validate caption
    if request.caption.trim().is_empty() {
        return Err(AppError::validation("Template caption is required"));
    }

    // Verify all channels belong to the user
    if !request.default_channels.is_empty() {
        channels::verify_channel_ownership(
            &context.state.pool,
            &request.default_channels,
            &context.user_id,
        )
        .await
        .map_err(|e| AppError::internal(&format!("Failed to verify channels: {}", e)))?;
    }

    // Generate template ID and timestamps
    let now = timestamp::now();

    let template_id = format!("template_{}_{}", context.user_id, now);

    let template = PostTemplate {
        id: template_id.clone(),
        user_id: context.user_id.clone(),
        name: request.name.trim().to_string(),
        description: request.description.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()),
        caption: request.caption,
        platform_captions: request.platform_captions,
        tags: parse_tags(request.tags.as_ref()),
        location: request.location.map(|l| l.trim().to_string()).filter(|l| !l.is_empty()),
        default_channels: request.default_channels,
        created_at: now,
        updated_at: now,
    };

    // Store layer already returns AppError, so we can use `?` directly
    post_templates::create_template(context.state.pool.as_sqlite(), template).await?;

    Ok(template_id)
}

/// Apply a template to create PostFormData
pub async fn apply_template(
    context: HandlerContext,
    request: ApplyTemplateRequest,
) -> Result<ApplyTemplateResult, AppError> {
    // Load template
    let template = post_templates::get_template(
        context.state.pool.as_sqlite(),
        &request.template_id,
        &context.user_id,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Template not found"))?;

    // Create variables for substitution
    let mut vars = request.variables.unwrap_or_else(|| {
        template_engine::create_default_variables()
    });

    // Override location if template has a default location and vars doesn't
    if vars.location.is_none() {
        vars.location = template.location.clone();
    }

    // Determine which caption to use based on selected channels
    let caption_template = if let Some(ref channel_ids) = request.selected_channels {
        if !channel_ids.is_empty() {
            // Load channels to get their types
            let channel_list = channels::list_channels(&context.state.pool, &context.user_id).await?;
            
            // Find the first selected channel and use its platform-specific caption
            if let Some(selected_channel) = channel_list.iter().find(|ch| channel_ids.contains(&ch.id)) {
                // Try to get platform-specific caption for this channel type
                let platform_key = selected_channel.channel_type.as_str();
                template.platform_captions
                    .get(platform_key)
                    .map(|s| s.as_str())
                    .unwrap_or(&template.caption)
            } else {
                &template.caption
            }
        } else {
            &template.caption
        }
    } else {
        &template.caption
    };
    
    let caption = template_engine::substitute_placeholders(caption_template, &vars);

    // Build PostFormData
    let form_data = PostFormData {
        caption,
        tags: if template.tags.is_empty() {
            None
        } else {
            Some(template.tags.join(", "))
        },
        location: vars.location.or(template.location),
        channels: template.default_channels,
        channel_specific_data: std::collections::HashMap::new(), // Empty by default
        schedule_type: "now".to_string(), // Default to "now", user can change
        schedule_time: None,
        media_url: None,
        media_type: "image".to_string(), // Default, user can change
        action: None,
        media_asset_id: None,
    };

    Ok(ApplyTemplateResult { form_data })
}

/// Update a post template
#[allow(clippy::too_many_arguments)]
pub async fn update_template(
    context: HandlerContext,
    template_id: String,
    name: Option<String>,
    description: Option<Option<String>>,
    caption: Option<String>,
    platform_captions: Option<std::collections::HashMap<String, String>>,
    tags: Option<String>,
    location: Option<Option<String>>,
    default_channels: Option<Vec<String>>,
) -> Result<(), AppError> {
    // Verify template exists and belongs to user
    let _template = post_templates::get_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Template not found"))?;

    // Validate name if provided
    if let Some(ref n) = name {
        if n.trim().is_empty() {
            return Err(AppError::validation("Template name cannot be empty"));
        }
    }

    // Validate caption if provided
    if let Some(ref c) = caption {
        if c.trim().is_empty() {
            return Err(AppError::validation("Template caption cannot be empty"));
        }
    }

    // Verify channels if provided
    if let Some(ref channels) = default_channels {
        if !channels.is_empty() {
            channels::verify_channel_ownership(
                &context.state.pool,
                channels,
                &context.user_id,
            )
            .await
            .map_err(|e| AppError::internal(&format!("Failed to verify channels: {}", e)))?;
        }
    }

    // Parse tags if provided
    let parsed_tags = tags.map(|t| parse_tags(Some(&t)));

    post_templates::update_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
        name,
        description,
        caption,
        platform_captions,
        parsed_tags,
        location,
        default_channels,
    )
    .await?;

    Ok(())
}

/// Delete a post template
pub async fn delete_template(
    context: HandlerContext,
    template_id: String,
) -> Result<(), AppError> {
    // Verify template exists and belongs to user
    let _template = post_templates::get_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Template not found"))?;

    post_templates::delete_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
    )
    .await?;

    Ok(())
}

