use axum::{
    extract::{Form, Path},
    response::{Html, IntoResponse, Redirect},
};
use askama::Template;
use super::index::ChannelSidebar;
use crate::http::ui::filters as filters;
use crate::store::{post_templates, channels};
use crate::types::PostTemplate;
use crate::http::context::HandlerContext;
use crate::http::error::AppError;
use crate::use_cases::templates::{
    CreateTemplateRequest,
    create_template, update_template, delete_template,
};
use serde::Deserialize;

#[derive(Template)]
#[template(path = "pages/admin/templates/index.html.j2")]
pub struct TemplatesIndexTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub templates: Vec<PostTemplate>,
}

#[derive(Template)]
#[template(path = "pages/admin/templates/new.html.j2")]
pub struct TemplateNewTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub available_channels: Vec<ChannelSidebar>,
}

#[derive(Template)]
#[template(path = "pages/admin/templates/edit.html.j2")]
pub struct TemplateEditTemplate {
    pub channels: Vec<ChannelSidebar>,
    pub new_channel_url: String,
    pub manage_channels_url: String,
    pub template: PostTemplate,
    pub available_channels: Vec<ChannelSidebar>,
    pub selected_channel_ids: Vec<String>,
}

#[derive(Deserialize)]
pub struct CreateTemplateForm {
    pub name: String,
    pub description: Option<String>,
    pub caption: String,
    #[serde(rename = "platform_caption_instagram")]
    pub platform_caption_instagram: Option<String>,
    #[serde(rename = "platform_caption_facebook")]
    pub platform_caption_facebook: Option<String>,
    #[serde(rename = "platform_caption_x")]
    pub platform_caption_x: Option<String>,
    #[serde(rename = "platform_caption_threads")]
    pub platform_caption_threads: Option<String>,
    #[serde(rename = "platform_caption_mastodon")]
    pub platform_caption_mastodon: Option<String>,
    #[serde(rename = "platform_caption_bluesky")]
    pub platform_caption_bluesky: Option<String>,
    pub tags: Option<String>,
    pub location: Option<String>,
    #[serde(rename = "default_channels[]")]
    pub default_channels: Vec<String>,
}

#[derive(Deserialize)]
pub struct UpdateTemplateForm {
    pub name: String,
    pub description: Option<String>,
    pub caption: String,
    #[serde(rename = "platform_caption_instagram")]
    pub platform_caption_instagram: Option<String>,
    #[serde(rename = "platform_caption_facebook")]
    pub platform_caption_facebook: Option<String>,
    #[serde(rename = "platform_caption_x")]
    pub platform_caption_x: Option<String>,
    #[serde(rename = "platform_caption_threads")]
    pub platform_caption_threads: Option<String>,
    #[serde(rename = "platform_caption_mastodon")]
    pub platform_caption_mastodon: Option<String>,
    #[serde(rename = "platform_caption_bluesky")]
    pub platform_caption_bluesky: Option<String>,
    pub tags: Option<String>,
    pub location: Option<String>,
    #[serde(rename = "default_channels[]")]
    pub default_channels: Vec<String>,
}

/// GET /admin/templates - List all templates
pub async fn templates_index(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Get channels for sidebar
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_sidebars: Vec<ChannelSidebar> = all_channels
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: false,
        })
        .collect();

    // Get templates
    let templates = post_templates::list_templates(
        context.state.pool.as_sqlite(),
        &context.user_id,
        None,
        None,
    ).await?;

    let template = TemplatesIndexTemplate {
        channels: channel_sidebars.clone(),
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        templates,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render templates index template: {}", e)))?;
    
    Ok(Html(body))
}

/// GET /admin/templates/new - Show template creation form
pub async fn template_new(
    context: HandlerContext,
) -> Result<impl IntoResponse, AppError> {
    // Get channels for sidebar and form
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_sidebars: Vec<ChannelSidebar> = all_channels
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: false,
        })
        .collect();

    let available_channels = channel_sidebars.clone();

    let template = TemplateNewTemplate {
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        available_channels,
    };

    let body = template
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render template new template: {}", e)))?;
    
    Ok(Html(body))
}

/// POST /admin/templates - Create new template
pub async fn template_create(
    context: HandlerContext,
    Form(form): Form<CreateTemplateForm>,
) -> Result<impl IntoResponse, AppError> {
    // Build platform-specific captions HashMap
    let mut platform_captions = std::collections::HashMap::new();
    if let Some(caption) = form.platform_caption_instagram.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Instagram".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_facebook.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Facebook".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_x.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("X".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_threads.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Threads".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_mastodon.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Mastodon".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_bluesky.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Bluesky".to_string(), caption);
    }
    
    let request = CreateTemplateRequest {
        name: form.name,
        description: form.description,
        caption: form.caption,
        platform_captions,
        tags: form.tags,
        location: form.location,
        default_channels: form.default_channels,
    };

    create_template(context, request).await?;

    Ok(Redirect::to("/admin/templates"))
}

/// GET /admin/templates/:id/edit - Show template edit form
pub async fn template_edit(
    context: HandlerContext,
    Path(template_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Load template
    let template = post_templates::get_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Template not found"))?;

    // Get channels for sidebar and form
    let all_channels = channels::list_channels(&context.state.pool, &context.user_id).await?;
    let channel_sidebars: Vec<ChannelSidebar> = all_channels
        .iter()
        .map(|ch| ChannelSidebar {
            id: ch.id.clone(),
            name: ch.name.clone(),
            url: format!("/admin/channels/{}", ch.id),
            icon: ch.channel_type.icon_class().to_string(),
            active: false,
        })
        .collect();

    let available_channels = channel_sidebars.clone();
    let selected_channel_ids = template.default_channels.clone();

    let template_data = TemplateEditTemplate {
        channels: channel_sidebars,
        new_channel_url: "/admin/channels/new".to_string(),
        manage_channels_url: "/admin/channels/manage".to_string(),
        template,
        available_channels,
        selected_channel_ids,
    };

    let body = template_data
        .render()
        .map_err(|e| AppError::internal(&format!("Failed to render template edit template: {}", e)))?;
    
    Ok(Html(body))
}

/// POST /admin/templates/:id - Update template
pub async fn template_update(
    context: HandlerContext,
    Path(template_id): Path<String>,
    Form(form): Form<UpdateTemplateForm>,
) -> Result<impl IntoResponse, AppError> {
    // Build platform-specific captions HashMap
    let mut platform_captions = std::collections::HashMap::new();
    if let Some(caption) = form.platform_caption_instagram.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Instagram".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_facebook.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Facebook".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_x.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("X".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_threads.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Threads".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_mastodon.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Mastodon".to_string(), caption);
    }
    if let Some(caption) = form.platform_caption_bluesky.filter(|s| !s.trim().is_empty()) {
        platform_captions.insert("Bluesky".to_string(), caption);
    }
    
    update_template(
        context,
        template_id,
        Some(form.name),
        Some(form.description),
        Some(form.caption),
        Some(platform_captions),
        form.tags,
        Some(form.location),
        Some(form.default_channels),
    )
    .await?;

    Ok(Redirect::to("/admin/templates"))
}

/// POST /admin/templates/:id/delete - Delete template
pub async fn template_delete(
    context: HandlerContext,
    Path(template_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_template(context, template_id).await?;

    Ok(Redirect::to("/admin/templates"))
}

/// POST /admin/templates/:id/use - Apply template and redirect to post creation
/// For now, redirects to post creation with template_id in query string
/// The frontend can fetch the template data via JavaScript
pub async fn template_use(
    context: HandlerContext,
    Path(template_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    // Verify template exists and belongs to user
    let _template = post_templates::get_template(
        context.state.pool.as_sqlite(),
        &template_id,
        &context.user_id,
    )
    .await?
    .ok_or_else(|| AppError::not_found("Template not found"))?;

    // Redirect to post creation with template_id
    // Frontend JavaScript can fetch and apply the template
    let redirect_url = format!("/admin/posts/new?template_id={}", template_id);

    Ok(Redirect::to(&redirect_url))
}

