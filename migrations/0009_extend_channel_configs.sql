-- Migration to extend channel_configs with platform-specific configuration data
-- This allows storing additional platform-specific fields (e.g., page_id for Facebook, instance_url for Mastodon)

-- Add config_data JSON column to store platform-specific configuration
-- This is in addition to access_token and user_id for backward compatibility
ALTER TABLE channel_configs ADD COLUMN config_data TEXT DEFAULT '{}';

-- Migrate existing Instagram configs to new format
-- For Instagram, we'll store user_ig_id in config_data as well for consistency
UPDATE channel_configs 
SET config_data = json_object('user_id', user_id)
WHERE config_data IS NULL OR config_data = '{}';

-- Create index for faster lookups (though JSON queries may be limited in SQLite)
-- Note: SQLite doesn't have great JSON indexing, but this helps with structure
CREATE INDEX IF NOT EXISTS idx_channel_configs_channel_id ON channel_configs(channel_id);

