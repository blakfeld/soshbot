-- Migration to add post_templates table
-- This table stores reusable post templates with placeholders for streamlined post creation

CREATE TABLE post_templates (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT, -- NULLABLE
    caption TEXT NOT NULL, -- Template caption with placeholders like {{date}}, {{location}}
    tags TEXT NOT NULL DEFAULT '[]', -- JSON array of default tags
    location TEXT, -- NULLABLE default location
    default_channels TEXT NOT NULL DEFAULT '[]', -- JSON array of default channel IDs
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- Create indexes for efficient querying
CREATE INDEX idx_post_templates_user_id ON post_templates(user_id);
CREATE INDEX idx_post_templates_user_created ON post_templates(user_id, created_at DESC);

