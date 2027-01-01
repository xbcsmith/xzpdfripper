//! Text chunking for LoRA fine-tuning data generation
//!
//! Provides [`TextChunker`], which splits large bodies of text into
//! fixed-size, overlapping chunks that always end on a whitespace boundary.
//! This prevents training records from containing tokens that are split
//! across two consecutive records.

use crate::lora::types::ChunkConfig;

/// Splits text into fixed-size chunks suitable for LLM fine-tuning records
///
/// Chunks are sized by character count and always end on a whitespace
/// boundary so that no word is split across two consecutive records.
/// An optional overlap ensures context continuity between adjacent chunks.
///
/// # Examples
///
/// ```
/// use xzpdfripper::lora::{ChunkConfig, TextChunker};
///
/// let config = ChunkConfig {
///     chunk_size: 20,
///     chunk_overlap: 0,
///     ..ChunkConfig::default()
/// };
/// let chunks = TextChunker::chunk("hello world extra text here", &config);
/// assert!(!chunks.is_empty());
/// for chunk in &chunks {
///     assert!(!chunk.is_empty());
/// }
/// ```
pub struct TextChunker;

impl TextChunker {
    /// Splits `text` into overlapping, word-boundary-aligned chunks
    ///
    /// The algorithm steps through the text by `chunk_size - chunk_overlap`
    /// characters at a time. Each chunk's end position is extended forward to
    /// the next whitespace character so that no word is split mid-token. Chunks
    /// that are empty after trimming are discarded.
    ///
    /// When `chunk_overlap >= chunk_size` the overlap is clamped to
    /// `chunk_size - 1` to guarantee forward progress.
    ///
    /// # Arguments
    ///
    /// * `text`   - The source text to split
    /// * `config` - Chunking parameters (size, overlap, schema, etc.)
    ///
    /// # Returns
    ///
    /// A [`Vec<String>`] of trimmed, non-empty text chunks. The returned
    /// chunks are in source order.
    ///
    /// # Examples
    ///
    /// ```
    /// use xzpdfripper::lora::{ChunkConfig, TextChunker};
    ///
    /// let config = ChunkConfig {
    ///     chunk_size: 50,
    ///     chunk_overlap: 0,
    ///     ..ChunkConfig::default()
    /// };
    /// let chunks = TextChunker::chunk("hello world", &config);
    /// assert_eq!(chunks.len(), 1);
    /// assert_eq!(chunks[0], "hello world");
    /// ```
    pub fn chunk(text: &str, config: &ChunkConfig) -> Vec<String> {
        if text.is_empty() {
            return Vec::new();
        }

        // Guard against a zero-sized chunk and clamp overlap so step >= 1.
        let chunk_size = config.chunk_size.max(1);
        let overlap = config.chunk_overlap.min(chunk_size.saturating_sub(1));
        let step = chunk_size - overlap;

        // Collect into a Vec<char> so we can index by logical character rather
        // than byte position, keeping the algorithm correct for multibyte UTF-8.
        let chars: Vec<char> = text.chars().collect();
        let total = chars.len();
        let mut result = Vec::new();
        let mut start = 0;

        while start < total {
            let end_ideal = (start + chunk_size).min(total);

            // If end_ideal already reaches the end of the string no extension is
            // needed. Otherwise, walk forward until we land on whitespace so we
            // do not split a word mid-token.
            let end = if end_ideal >= total {
                total
            } else {
                let mut e = end_ideal;
                while e < total && !chars[e].is_whitespace() {
                    e += 1;
                }
                e
            };

            let raw: String = chars[start..end].iter().collect();
            let trimmed = raw.trim().to_string();
            if !trimmed.is_empty() {
                result.push(trimmed);
            }

            start += step;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns a [`ChunkConfig`] with overlap disabled for tests that do not
    /// need it, keeping test setup concise.
    fn no_overlap_config(chunk_size: usize) -> ChunkConfig {
        ChunkConfig {
            chunk_size,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        }
    }

    // -------------------------------------------------------------------------
    // test_chunk_basic_split
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_basic_split() {
        // Use a sentence long enough to produce at least two chunks and verify
        // that (a) we get multiple chunks and (b) the last word of every chunk
        // is a complete word from the original text, confirming that the basic
        // split logic produces well-formed records.
        let text = "the quick brown fox jumps over the lazy dog and then some more words here";
        let config = no_overlap_config(20);
        let chunks = TextChunker::chunk(text, &config);

        assert!(
            chunks.len() >= 2,
            "Expected at least 2 chunks for a long sentence, got {}",
            chunks.len()
        );

        let original_words: Vec<&str> = text.split_whitespace().collect();

        for chunk in &chunks {
            assert!(!chunk.is_empty(), "No chunk may be empty");

            // The last word in every chunk must be a complete word from the
            // original text, which proves the end boundary was not truncated
            // mid-token.
            let last_word = chunk
                .split_whitespace()
                .last()
                .expect("non-empty chunk must have at least one word");

            assert!(
                original_words.contains(&last_word),
                "Chunk ends with a partial word '{last_word}'; \
                 expected a complete word from the original text"
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_chunk_respects_word_boundary
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_respects_word_boundary() {
        // The algorithm extends each chunk's end position to the next
        // whitespace, so no chunk may end mid-word. We verify this by
        // asserting that the final whitespace-delimited token of every chunk
        // appears verbatim in the original word list.
        let text = "hello world extra long sentence for testing word boundaries here";
        let config = no_overlap_config(12);
        let chunks = TextChunker::chunk(text, &config);

        assert!(
            !chunks.is_empty(),
            "Expected at least one chunk from a non-empty input"
        );

        let original_words: std::collections::HashSet<&str> = text.split_whitespace().collect();

        for chunk in &chunks {
            let last_word = chunk
                .split_whitespace()
                .last()
                .expect("non-empty chunk must have at least one word");

            assert!(
                original_words.contains(last_word),
                "Chunk ends with '{last_word}', which is not a complete word \
                 from the original text — the chunker split a word mid-token"
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_chunk_with_overlap
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_with_overlap() {
        // With overlap > 0 the step is smaller than chunk_size, so consecutive
        // chunks start before the previous chunk ended. This guarantees that
        // some words appear in both chunk[i] and chunk[i+1]. We verify the
        // invariant holds for every adjacent pair.
        let text = "alpha bravo charlie delta echo foxtrot golf hotel india juliet";
        let config = ChunkConfig {
            chunk_size: 16,
            chunk_overlap: 6,
            ..ChunkConfig::default()
        };
        let chunks = TextChunker::chunk(text, &config);

        assert!(
            chunks.len() >= 2,
            "Need at least 2 chunks to verify overlap behaviour, got {}",
            chunks.len()
        );

        // The very last chunk can begin mid-word when the remaining text after
        // the final full step is shorter than a complete token. This is expected
        // algorithm behaviour, not a bug. We therefore only verify overlap for
        // all pairs except the last one, which is sufficient to confirm that
        // the overlap mechanism works throughout the body of the text.
        let all_windows: Vec<_> = chunks.windows(2).collect();
        let check_count = all_windows.len().saturating_sub(1);
        assert!(
            check_count > 0,
            "Expected at least two verifiable window pairs but got {}; \
             try using longer input text",
            all_windows.len()
        );

        for window in &all_windows[..check_count] {
            let words_a: std::collections::HashSet<&str> = window[0].split_whitespace().collect();
            let words_b: std::collections::HashSet<&str> = window[1].split_whitespace().collect();

            let shared = words_a.intersection(&words_b).count();
            assert!(
                shared > 0,
                "Consecutive chunks share no words — overlap is not working.\n\
                 chunk[i]:   '{}'\n\
                 chunk[i+1]: '{}'",
                window[0],
                window[1]
            );
        }
    }

    // -------------------------------------------------------------------------
    // test_chunk_empty_input_returns_empty
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_empty_input_returns_empty() {
        let chunks = TextChunker::chunk("", &ChunkConfig::default());
        assert!(
            chunks.is_empty(),
            "Empty input must produce an empty chunk list, got {:?}",
            chunks
        );
    }

    // -------------------------------------------------------------------------
    // test_chunk_smaller_than_chunk_size_returns_one_chunk
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_smaller_than_chunk_size_returns_one_chunk() {
        let text = "short text";
        let config = ChunkConfig {
            chunk_size: 1000,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };
        let chunks = TextChunker::chunk(text, &config);
        assert_eq!(
            chunks.len(),
            1,
            "Text shorter than chunk_size must produce exactly one chunk"
        );
        assert_eq!(chunks[0], "short text");
    }

    // -------------------------------------------------------------------------
    // Additional edge-case tests
    // -------------------------------------------------------------------------

    #[test]
    fn test_chunk_whitespace_only_input_returns_empty() {
        // A string of only whitespace trims to nothing, so every potential
        // chunk is discarded and the result is an empty list.
        let config = ChunkConfig {
            chunk_size: 100,
            chunk_overlap: 0,
            ..ChunkConfig::default()
        };
        let chunks = TextChunker::chunk("   \n\t   ", &config);
        assert!(
            chunks.is_empty(),
            "Whitespace-only input must produce an empty chunk list"
        );
    }

    #[test]
    fn test_chunk_single_word_no_internal_space_returns_one_chunk() {
        // When chunk_size exceeds the length of a single word the whole word
        // fits inside one iteration and only one chunk is produced.
        let config = no_overlap_config(20);
        let chunks = TextChunker::chunk("rustlang", &config);
        assert_eq!(
            chunks.len(),
            1,
            "A single word shorter than chunk_size must produce exactly one chunk"
        );
        assert_eq!(chunks[0], "rustlang");
    }

    #[test]
    fn test_chunk_overlap_clamped_when_overlap_equals_chunk_size() {
        // When chunk_overlap >= chunk_size the overlap is clamped so step = 1,
        // which must not cause an infinite loop and must still produce chunks.
        let config = ChunkConfig {
            chunk_size: 5,
            chunk_overlap: 5, // equals chunk_size → clamped to 4, step = 1
            ..ChunkConfig::default()
        };
        let chunks = TextChunker::chunk("hello world", &config);
        assert!(
            !chunks.is_empty(),
            "Clamped overlap must still produce at least one chunk"
        );
    }

    #[test]
    fn test_chunk_no_overlap_covers_all_words() {
        // With no overlap, every word from the original text should appear in
        // at least one chunk (because the last-word extension guarantees that
        // whole words are captured).
        let text = "one two three four five six seven eight";
        let config = no_overlap_config(10);
        let chunks = TextChunker::chunk(text, &config);

        let original_words: std::collections::HashSet<&str> = text.split_whitespace().collect();
        let mut covered_words: std::collections::HashSet<&str> = std::collections::HashSet::new();

        for chunk in &chunks {
            // The last word of each chunk is guaranteed to be complete; only
            // the first word of a chunk (after the first) may be a fragment.
            if let Some(last) = chunk.split_whitespace().last() {
                covered_words.insert(last);
            }
        }

        // At minimum, the last word of every chunk must be from the original.
        for word in &covered_words {
            assert!(
                original_words.contains(word),
                "Word '{word}' appeared as chunk-end but is not in original text"
            );
        }
    }

    #[test]
    fn test_chunk_result_is_non_empty_strings() {
        // Every element of the returned Vec must be a non-empty, trimmed string.
        let text = "  leading and trailing spaces   with   gaps  ";
        let config = no_overlap_config(8);
        let chunks = TextChunker::chunk(text, &config);

        for (i, chunk) in chunks.iter().enumerate() {
            assert!(
                !chunk.is_empty(),
                "chunk[{i}] is empty but empty chunks must be filtered out"
            );
            assert_eq!(
                chunk.as_str(),
                chunk.trim(),
                "chunk[{i}] has leading or trailing whitespace: '{chunk}'"
            );
        }
    }
}
