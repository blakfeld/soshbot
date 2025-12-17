-- Migration to support posts with multiple channels
-- Step 1: Create post_channels junction table
CREATE TABLE post_channels (
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    channel_id TEXT NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    channel_specific_data TEXT DEFAULT '{}', -- JSON object for channel-specific data (tags, hashtags, etc.)
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL,
    PRIMARY KEY (post_id, channel_id)
);

-- Step 2: Migrate existing data from posts.channel_id to post_channels
INSERT INTO post_channels (post_id, channel_id, channel_specific_data, created_at, updated_at)
SELECT id, channel_id, '{}', created_at, updated_at
FROM posts
WHERE channel_id IS NOT NULL AND channel_id != '';

-- Step 3: Update posts table - make media_url and location nullable, remove channel_id
-- SQLite doesn't support ALTER COLUMN, so we need to recreate the table
CREATE TABLE posts_new (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    media_url TEXT, -- Now nullable
    caption TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '[]', -- JSON array stored as TEXT
    location TEXT, -- Now nullable
    media_type TEXT NOT NULL,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- Copy data from old table to new table
INSERT INTO posts_new (id, user_id, media_url, caption, tags, location, media_type, created_at, updated_at)
SELECT id, user_id, 
       CASE WHEN media_url = '' THEN NULL ELSE media_url END,
       caption, tags,
       CASE WHEN location = '' THEN NULL ELSE location END,
       media_type, created_at, updated_at
FROM posts;

-- Drop old table and rename new one
DROP TABLE posts;
ALTER TABLE posts_new RENAME TO posts;

-- Step 4: Update scheduled_posts to have its own id
CREATE TABLE scheduled_posts_new (
    id TEXT PRIMARY KEY,
    post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
    schedule_time BIGINT NOT NULL,
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- Migrate existing scheduled_posts data
INSERT INTO scheduled_posts_new (id, post_id, schedule_time, created_at, updated_at)
SELECT post_id || '_scheduled', post_id, schedule_time, created_at, updated_at
FROM scheduled_posts;

DROP TABLE scheduled_posts;
ALTER TABLE scheduled_posts_new RENAME TO scheduled_posts;

-- Create index for faster lookups
CREATE INDEX idx_post_channels_post_id ON post_channels(post_id);
CREATE INDEX idx_post_channels_channel_id ON post_channels(channel_id);
CREATE INDEX idx_scheduled_posts_schedule_time ON scheduled_posts(schedule_time);
CREATE INDEX idx_scheduled_posts_post_id ON scheduled_posts(post_id);

