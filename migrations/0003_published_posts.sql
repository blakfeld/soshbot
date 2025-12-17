-- Migration to add published_posts tracking table
-- This table tracks successful and failed post publishes for history and analytics

CREATE TABLE published_posts (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE SET NULL, -- SET NULL to preserve history even if post is deleted
    channel_id TEXT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    published_at BIGINT NOT NULL,
    ig_media_id TEXT, -- Instagram media ID if applicable, NULL for other platforms or failures
    status TEXT NOT NULL DEFAULT 'success', -- 'success', 'failed', 'partial'
    error_message TEXT, -- Error details if status is 'failed'
    retry_count INTEGER DEFAULT 0,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- Create indexes for efficient querying
CREATE INDEX idx_published_posts_user_id ON published_posts(user_id);
CREATE INDEX idx_published_posts_post_id ON published_posts(post_id);
CREATE INDEX idx_published_posts_channel_id ON published_posts(channel_id);
CREATE INDEX idx_published_posts_published_at ON published_posts(published_at);
CREATE INDEX idx_published_posts_status ON published_posts(status);
CREATE INDEX idx_published_posts_user_published ON published_posts(user_id, published_at);

