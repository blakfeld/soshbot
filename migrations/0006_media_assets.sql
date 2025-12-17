-- Migration to create media_assets table
-- This enables a media library system for organizing, reusing, and managing uploaded media assets

CREATE TABLE media_assets (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    filename TEXT NOT NULL,
    stored_filename TEXT NOT NULL,
    file_path TEXT NOT NULL,
    file_size BIGINT NOT NULL,
    mime_type TEXT NOT NULL,
    width INTEGER,
    height INTEGER,
    duration INTEGER,
    thumbnail_path TEXT,
    file_hash TEXT, -- SHA256 hash for duplicate detection
    tags TEXT NOT NULL DEFAULT '[]', -- JSON array stored as TEXT
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    deleted_at BIGINT
);

-- Create indexes for efficient querying
CREATE INDEX idx_media_assets_user_id ON media_assets(user_id);
CREATE INDEX idx_media_assets_deleted_at ON media_assets(deleted_at) WHERE deleted_at IS NULL;
CREATE INDEX idx_media_assets_mime_type ON media_assets(mime_type);
CREATE INDEX idx_media_assets_created_at ON media_assets(created_at DESC);
CREATE INDEX idx_media_assets_file_hash ON media_assets(file_hash) WHERE file_hash IS NOT NULL;

-- Create junction table to link posts to media assets (many-to-many relationship)
CREATE TABLE post_media_assets (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    media_asset_id TEXT NOT NULL REFERENCES media_assets(id) ON DELETE CASCADE,
    created_at BIGINT NOT NULL,
    PRIMARY KEY (post_id, media_asset_id)
);

CREATE INDEX idx_post_media_assets_post_id ON post_media_assets(post_id);
CREATE INDEX idx_post_media_assets_media_asset_id ON post_media_assets(media_asset_id);

