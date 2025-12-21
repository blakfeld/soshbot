-- Migration to add platform-specific captions to post templates
-- This allows different caption templates for different social media platforms

-- Add platform_captions column (JSON object mapping channel_type to caption template)
ALTER TABLE post_templates ADD COLUMN platform_captions TEXT DEFAULT '{}';

-- Migrate existing captions to platform_captions with a default "all" key
-- This preserves backward compatibility
UPDATE post_templates 
SET platform_captions = json_object('all', caption)
WHERE platform_captions IS NULL OR platform_captions = '{}';

