use crate::services::bluesky::types::{Facet, FacetFeature, ByteSlice};
use crate::services::bluesky::client::BlueskyClient;
use tracing::warn;

/// Parse text and extract facets (mentions, links, hashtags)
/// If client is provided, resolves mentions to actual DIDs
pub async fn parse_facets(
    text: &str,
    client: Option<&BlueskyClient>,
) -> Vec<Facet> {
    let mut facets = Vec::new();
    
    // Find mentions (@handle)
    let mention_pattern = regex::Regex::new(r"@(\w+(?:\.\w+)*)").unwrap();
    for mat in mention_pattern.find_iter(text) {
        let start = mat.start();
        let end = mat.end();
        let mention_text = &text[start..end];
        
        // Extract handle (without @)
        let handle = &mention_text[1..];
        
        // Resolve handle to DID if client is available
        let did = if let Some(client) = client {
            match client.resolve_handle(handle).await {
                Ok(resolved_did) => resolved_did,
                Err(e) => {
                    // Log warning but continue with placeholder
                    warn!("Failed to resolve Bluesky handle {}: {}. Using placeholder DID.", handle, e);
                    format!("did:plc:{}", handle) // Fallback to placeholder
                }
            }
        } else {
            format!("did:plc:{}", handle) // Placeholder if no client
        };
        
        let byte_start = text[..start].len();
        let byte_end = text[..end].len();
        
        facets.push(Facet {
            index: ByteSlice {
                byte_start,
                byte_end,
            },
            features: vec![FacetFeature::Mention {
                did,
            }],
        });
    }
    
    // Find links (http://, https://)
    let link_pattern = regex::Regex::new(r"https?://[^\s]+").unwrap();
    for mat in link_pattern.find_iter(text) {
        let start = mat.start();
        let end = mat.end();
        let url = &text[start..end];
        
        let byte_start = text[..start].len();
        let byte_end = text[..end].len();
        
        facets.push(Facet {
            index: ByteSlice {
                byte_start,
                byte_end,
            },
            features: vec![FacetFeature::Link {
                uri: url.to_string(),
            }],
        });
    }
    
    // Find hashtags (#tag)
    let hashtag_pattern = regex::Regex::new(r"#(\w+)").unwrap();
    for mat in hashtag_pattern.find_iter(text) {
        let start = mat.start();
        let end = mat.end();
        let tag_text = &text[start..end];
        let tag = &tag_text[1..]; // Remove #
        
        let byte_start = text[..start].len();
        let byte_end = text[..end].len();
        
        facets.push(Facet {
            index: ByteSlice {
                byte_start,
                byte_end,
            },
            features: vec![FacetFeature::Tag {
                tag: tag.to_string(),
            }],
        });
    }
    
    facets
}

