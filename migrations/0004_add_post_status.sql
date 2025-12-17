-- Migration to add post status field
-- This allows posts to be in draft, scheduled, or published states

-- Step 1: Create new posts table with status column
CREATE TABLE posts_new (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    media_url TEXT,
    caption TEXT NOT NULL,
    tags TEXT NOT NULL DEFAULT '[]',
    location TEXT,
    media_type TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft', -- 'draft', 'scheduled', 'published'
    created_at BIGINT NOT NULL,
    updated_at BIGINT NOT NULL
);

-- Step 2: Migrate existing data
-- Existing posts should be 'scheduled' if they have a scheduled_posts entry, otherwise 'draft'
INSERT INTO posts_new (id, user_id, media_url, caption, tags, location, media_type, status, created_at, updated_at)
SELECT 
    p.id, 
    p.user_id, 
    p.media_url, 
    p.caption, 
    p.tags, 
    p.location, 
    p.media_type,
    CASE 
        WHEN EXISTS (SELECT 1 FROM scheduled_posts sp WHERE sp.post_id = p.id) THEN 'scheduled'
        ELSE 'draft'
    END as status,
    p.created_at, 
    p.updated_at
FROM posts p;

-- Step 3: Replace old table
DROP TABLE posts;
ALTER TABLE posts_new RENAME TO posts;

-- Step 4: Create index for status queries
CREATE INDEX idx_posts_status ON posts(status);
CREATE INDEX idx_posts_user_status ON posts(user_id, status);

