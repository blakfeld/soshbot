use crate::types::TemplateVariables;

/// Substitute placeholders in a template string with values from TemplateVariables
/// 
/// Supported placeholders:
/// - {{date}} - Formatted date (e.g., "2024-12-20")
/// - {{time}} - Formatted time (e.g., "14:30")
/// - {{datetime}} - Combined date and time (e.g., "2024-12-20 14:30")
/// - {{location}} - Location string
/// - {{custom_field}} - Custom variables from TemplateVariables.custom map
/// 
/// If a placeholder is not found in the variables, it will be replaced with an empty string.
pub fn substitute_placeholders(template: &str, vars: &TemplateVariables) -> String {
    let mut result = template.to_string();
    
    // Built-in variables
    if let Some(ref date) = vars.date {
        result = result.replace("{{date}}", date);
    } else {
        result = result.replace("{{date}}", "");
    }
    
    if let Some(ref time) = vars.time {
        result = result.replace("{{time}}", time);
    } else {
        result = result.replace("{{time}}", "");
    }
    
    if let Some(ref datetime) = vars.datetime {
        result = result.replace("{{datetime}}", datetime);
    } else {
        result = result.replace("{{datetime}}", "");
    }
    
    if let Some(ref location) = vars.location {
        result = result.replace("{{location}}", location);
    } else {
        result = result.replace("{{location}}", "");
    }
    
    // Custom variables - iterate through all custom variables
    for (key, value) in &vars.custom {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    
    result
}

/// Create default TemplateVariables with current date/time
pub fn create_default_variables() -> TemplateVariables {
    use chrono::Local;
    
    let now = Local::now();
    let date = now.format("%Y-%m-%d").to_string();
    let time = now.format("%H:%M").to_string();
    let datetime = now.format("%Y-%m-%d %H:%M").to_string();
    
    TemplateVariables {
        date: Some(date),
        time: Some(time),
        datetime: Some(datetime),
        location: None,
        custom: std::collections::HashMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitute_date() {
        let vars = TemplateVariables {
            date: Some("2024-12-20".to_string()),
            ..Default::default()
        };
        
        let template = "Today is {{date}}";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "Today is 2024-12-20");
    }

    #[test]
    fn test_substitute_time() {
        let vars = TemplateVariables {
            time: Some("14:30".to_string()),
            ..Default::default()
        };
        
        let template = "The time is {{time}}";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "The time is 14:30");
    }

    #[test]
    fn test_substitute_datetime() {
        let vars = TemplateVariables {
            datetime: Some("2024-12-20 14:30".to_string()),
            ..Default::default()
        };
        
        let template = "Posted at {{datetime}}";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "Posted at 2024-12-20 14:30");
    }

    #[test]
    fn test_substitute_location() {
        let vars = TemplateVariables {
            location: Some("New York".to_string()),
            ..Default::default()
        };
        
        let template = "Check out {{location}}!";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "Check out New York!");
    }

    #[test]
    fn test_substitute_custom() {
        let mut custom = std::collections::HashMap::new();
        custom.insert("product".to_string(), "Widget Pro".to_string());
        custom.insert("price".to_string(), "$99".to_string());
        let vars = TemplateVariables {
            custom,
            ..Default::default()
        };
        
        let template = "Buy {{product}} for {{price}} today!";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "Buy Widget Pro for $99 today!");
    }

    #[test]
    fn test_multiple_placeholders() {
        let vars = TemplateVariables {
            date: Some("2024-12-20".to_string()),
            location: Some("Paris".to_string()),
            ..Default::default()
        };
        
        let template = "On {{date}}, I visited {{location}}. It was amazing!";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "On 2024-12-20, I visited Paris. It was amazing!");
    }

    #[test]
    fn test_missing_variables() {
        let vars = TemplateVariables::default();
        
        let template = "Date: {{date}}, Location: {{location}}";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, "Date: , Location: ");
    }

    #[test]
    fn test_no_placeholders() {
        let vars = TemplateVariables::default();
        
        let template = "This is a plain text template with no placeholders.";
        let result = substitute_placeholders(template, &vars);
        assert_eq!(result, template);
    }

    #[test]
    fn test_create_default_variables() {
        let vars = create_default_variables();
        assert!(vars.date.is_some());
        assert!(vars.time.is_some());
        assert!(vars.datetime.is_some());
    }
}

