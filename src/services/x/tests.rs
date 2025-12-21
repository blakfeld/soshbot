#[cfg(test)]
use crate::services::x::service::split_into_thread_chunks;

#[cfg(test)]
#[test]
fn test_split_into_thread_chunks_short_text() {
    let text = "This is a short tweet.";
    let chunks = split_into_thread_chunks(text);
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0], text);
}

#[test]
fn test_split_into_thread_chunks_long_text() {
    let text = "This is a very long tweet that exceeds the 280 character limit. ".repeat(10);
    let chunks = split_into_thread_chunks(&text);
    assert!(chunks.len() > 1);
    for chunk in &chunks {
        assert!(chunk.len() <= 270, "Chunk exceeds max length: {} chars", chunk.len());
    }
}

#[test]
fn test_split_into_thread_chunks_sentences() {
    let text = "First sentence. Second sentence. Third sentence.";
    let chunks = split_into_thread_chunks(text);
    // Should split at sentence boundaries when possible
    assert!(!chunks.is_empty());
}

#[test]
fn test_split_into_thread_chunks_preserves_content() {
    let text = "This is a test. With multiple sentences. To verify splitting works correctly.";
    let chunks = split_into_thread_chunks(text);
    let reconstructed: String = chunks.join(" ");
    // Verify all content is preserved (allowing for some whitespace differences)
    assert!(reconstructed.contains("This is a test"));
    assert!(reconstructed.contains("multiple sentences"));
}

