#[cfg(test)]
use crate::services::bluesky::facets::parse_facets;

#[cfg(test)]
#[tokio::test]
async fn test_parse_facets_mentions() {
        let text = "Hello @user.bsky.social how are you?";
        let facets = parse_facets(text, None).await;
        
        assert_eq!(facets.len(), 1);
        assert!(facets[0].features.iter().any(|f| {
            matches!(f, crate::services::bluesky::types::FacetFeature::Mention { .. })
        }));
    }

#[tokio::test]
async fn test_parse_facets_links() {
    let text = "Check out https://example.com for more info";
    let facets = parse_facets(text, None).await;
    
    assert_eq!(facets.len(), 1);
    assert!(facets[0].features.iter().any(|f| {
        matches!(f, crate::services::bluesky::types::FacetFeature::Link { .. })
    }));
}

#[tokio::test]
async fn test_parse_facets_hashtags() {
    let text = "This is #awesome and #cool";
    let facets = parse_facets(text, None).await;
    
    assert_eq!(facets.len(), 2);
    assert!(facets.iter().all(|f| {
        f.features.iter().any(|feat| {
            matches!(feat, crate::services::bluesky::types::FacetFeature::Tag { .. })
        })
    }));
}

#[tokio::test]
async fn test_parse_facets_multiple() {
    let text = "Hey @user check out https://example.com and #hashtag";
    let facets = parse_facets(text, None).await;
    
    assert_eq!(facets.len(), 3); // Mention, link, hashtag
}

#[tokio::test]
async fn test_parse_facets_no_matches() {
    let text = "Just plain text with no special formatting";
    let facets = parse_facets(text, None).await;
    
    assert_eq!(facets.len(), 0);
}

#[cfg(test)]
use crate::services::bluesky::client::BlueskyClient;

#[test]
fn test_count_graphemes_simple() {
    let text = "Hello";
    let count = BlueskyClient::count_graphemes(text);
    assert_eq!(count, 5);
}

#[test]
fn test_count_graphemes_with_emoji() {
    // Emojis are single graphemes
    let text = "Hello 👋";
    let count = BlueskyClient::count_graphemes(text);
    assert_eq!(count, 7); // 5 letters + 1 space + 1 emoji
}

#[test]
fn test_count_graphemes_unicode() {
    // Test with various Unicode characters
    let text = "Café";
    let count = BlueskyClient::count_graphemes(text);
    assert_eq!(count, 4); // C, a, f, é (é is a single grapheme)
}

#[test]
fn test_count_graphemes_empty() {
    let text = "";
    let count = BlueskyClient::count_graphemes(text);
    assert_eq!(count, 0);
}

#[test]
fn test_count_graphemes_limit() {
    // Test that we can count up to 300 graphemes
    let text = "a".repeat(300);
    let count = BlueskyClient::count_graphemes(&text);
    assert_eq!(count, 300);
}

#[cfg(test)]
use crate::services::bluesky::types::{CreateRecordRequest, PostRecord, PostEmbed, EmbedImage, BlobRef};

#[test]
fn test_post_record_structure() {
    let record = PostRecord {
        text: "Test post".to_string(),
        created_at: "2024-01-01T00:00:00Z".to_string(),
        facets: None,
        embed: None,
    };
    
    assert_eq!(record.text, "Test post");
    assert_eq!(record.created_at, "2024-01-01T00:00:00Z");
}

#[test]
fn test_create_record_request_structure() {
    let record = PostRecord {
        text: "Test".to_string(),
        created_at: "2024-01-01T00:00:00Z".to_string(),
        facets: None,
        embed: None,
    };
    
    let request = CreateRecordRequest {
        repo: "did:plc:test123".to_string(),
        collection: "app.bsky.feed.post".to_string(),
        record,
    };
    
    assert_eq!(request.repo, "did:plc:test123");
    assert_eq!(request.collection, "app.bsky.feed.post");
}

#[test]
fn test_post_embed_structure() {
    use crate::services::bluesky::types::BlobRefData;
    
    let blob_ref = BlobRef {
        type_field: "blob".to_string(),
        ref_field: BlobRefData {
            link: "ref123".to_string(),
        },
        mime_type: "image/jpeg".to_string(),
        size: 1024,
    };
    
    let embed = PostEmbed {
        type_field: "app.bsky.embed.images".to_string(),
        images: vec![
            EmbedImage {
                image: blob_ref,
                alt: "Test image".to_string(),
            }
        ],
    };
    
    assert_eq!(embed.type_field, "app.bsky.embed.images");
    assert_eq!(embed.images.len(), 1);
    assert_eq!(embed.images[0].alt, "Test image");
}

