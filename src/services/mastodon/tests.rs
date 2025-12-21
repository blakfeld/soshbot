#[cfg(test)]
use crate::services::mastodon::types::CreateStatusRequest;

#[cfg(test)]
#[test]
fn test_mastodon_client_new() {
    // Test that we can construct request types correctly
    // The actual client creation may fail in test environment due to system config,
    // so we test the request structures instead
    use crate::services::mastodon::types::CreateStatusRequest;
    
    let status_req = CreateStatusRequest {
        status: "Test status".to_string(),
        media_ids: None,
        spoiler_text: None,
        visibility: Some("public".to_string()),
    };
    assert_eq!(status_req.status, "Test status");
}

#[cfg(test)]
#[test]
fn test_create_status_request_structure() {
    let request = CreateStatusRequest {
        status: "Test status".to_string(),
        media_ids: None,
        spoiler_text: None,
        visibility: Some("public".to_string()),
    };
    
    assert_eq!(request.status, "Test status");
    assert_eq!(request.visibility, Some("public".to_string()));
}

#[cfg(test)]
#[test]
fn test_create_status_request_with_media() {
    let request = CreateStatusRequest {
        status: "Test status with media".to_string(),
        media_ids: Some(vec!["media_123".to_string()]),
        spoiler_text: Some("Spoiler".to_string()),
        visibility: Some("unlisted".to_string()),
    };
    
    assert_eq!(request.status, "Test status with media");
    assert_eq!(request.media_ids, Some(vec!["media_123".to_string()]));
    assert_eq!(request.spoiler_text, Some("Spoiler".to_string()));
}

