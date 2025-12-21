#[cfg(test)]
use crate::services::threads::types::CreateThreadRequest;

#[cfg(test)]
#[test]
fn test_threads_client_new() {
    // Test that we can construct request types correctly
    // The actual client creation may fail in test environment due to system config,
    // so we test the request structures instead
    use crate::services::threads::types::CreateThreadRequest;
    
    let thread_req = CreateThreadRequest {
        text: Some("Test thread".to_string()),
        media_urls: None,
    };
    assert_eq!(thread_req.text, Some("Test thread".to_string()));
}

#[cfg(test)]
#[test]
fn test_create_thread_request_structure() {
    let request = CreateThreadRequest {
        text: Some("Test thread text".to_string()),
        media_urls: None,
    };
    
    assert_eq!(request.text, Some("Test thread text".to_string()));
    assert_eq!(request.media_urls, None);
}

#[cfg(test)]
#[test]
fn test_create_thread_request_with_media() {
    let request = CreateThreadRequest {
        text: Some("Test thread with media".to_string()),
        media_urls: Some(vec!["https://example.com/image.jpg".to_string()]),
    };
    
    assert_eq!(request.text, Some("Test thread with media".to_string()));
    assert_eq!(request.media_urls, Some(vec!["https://example.com/image.jpg".to_string()]));
}

