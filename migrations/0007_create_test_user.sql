-- Migration to create test user for development/testing
-- Email: test@example.com
-- Password: password123

-- Only insert if the user doesn't already exist
INSERT INTO users (id, name, email, password, created_at, updated_at)
SELECT 
    'user_test',
    'Test User',
    'test@example.com',
    '$2b$12$J0yMmV0NUCNWfEGHN0ynAeYlR9JUTmKiCw53shVixu4RE8Zu1gSw6',
    CAST(strftime('%s', 'now') AS INTEGER),
    CAST(strftime('%s', 'now') AS INTEGER)
WHERE NOT EXISTS (
    SELECT 1 FROM users WHERE email = 'test@example.com'
);

