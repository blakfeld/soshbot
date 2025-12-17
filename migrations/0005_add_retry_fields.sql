-- Migration to add retry fields to published_posts table
-- This enables automatic retry logic for failed post publishes

-- Add retry-related fields
ALTER TABLE published_posts ADD COLUMN last_retry_at BIGINT;
ALTER TABLE published_posts ADD COLUMN next_retry_at BIGINT;
ALTER TABLE published_posts ADD COLUMN max_retries INTEGER DEFAULT 3;

-- Create index for efficient retry querying
CREATE INDEX idx_published_posts_next_retry ON published_posts(next_retry_at) WHERE next_retry_at IS NOT NULL;
CREATE INDEX idx_published_posts_retry_status ON published_posts(status, retry_count, next_retry_at) WHERE status = 'failed';


