# Cypress E2E Tests

This directory contains end-to-end tests for the Social Media Manager application using Cypress.

## Setup

1. Install dependencies:
```bash
npm install
```

2. Make sure your application server is running on `http://localhost:3000`:
```bash
# In a separate terminal, start your Rust server
cargo run --bin server
```

## Running Tests

### Open Cypress Test Runner (Interactive Mode)
```bash
npm run cypress:open
```

### Run Tests Headlessly
```bash
npm run cypress:run
```

Or simply:
```bash
npm test
```

## Test Structure

### Authentication Tests (`auth.cy.js`)
- Login page functionality
- Register page functionality
- Form validation
- Logout functionality

### Navigation Tests (`navigation.cy.js`)
- Navbar navigation links
- Admin dashboard
- Sidebar navigation

### Posts Management Tests (`posts.cy.js`)
- Posts list page
- Create new post
- Edit existing post
- Delete post
- Form validation and interactions

### Channels Management Tests (`channels.cy.js`)
- Channels list page
- Create new channel
- Edit existing channel
- Delete channel
- Form validation

### Forms and Buttons Tests (`forms-and-buttons.cy.js`)
- Post form interactions
- Channel form interactions
- Button functionality (Back, Cancel, Navigation)
- Form validation across all forms
- Dropdown menus
- Filter buttons
- Schedule time input visibility
- Channel-specific settings

### Published Posts Tests (`published-posts.cy.js`)
- Published posts list
- Statistics display
- Filtering (All, Successful, Failed)
- Retry functionality for failed posts

### Media Management Tests (`media.cy.js`)
- Media library page
- Upload media modal
- Filter media by type (images/videos)
- View and delete media
- Media metadata display
- Reference count tracking

### Templates Management Tests (`templates.cy.js`)
- Templates list page
- Create new template
- Edit existing template
- Use template to create post
- Delete template
- Platform-specific caption fields
- Template preview functionality

### Channel Posts Tests (`channel-posts.cy.js`)
- View posts for a specific channel
- Channel-specific post management
- Navigation from sidebar
- Post status display per channel

### Bulk Operations Tests (`bulk-operations.cy.js`)
- Bulk actions toolbar
- Select all functionality
- Bulk delete posts
- Bulk status update
- Bulk schedule posts
- Selection management

## Test Data

Test data is stored in `cypress/fixtures/example.json`. The default test user credentials are:
- Email: `test@example.com`
- Password: `password123`

## Custom Commands

The following custom commands are available:

- `cy.login(email, password)` - Logs in a user
- `cy.logout()` - Logs out the current user
- `cy.waitForPageLoad()` - Waits for the page to fully load

## Configuration

Cypress configuration is in `cypress.config.js`. The base URL is set to `http://localhost:3000`.

## Notes

- Tests are designed to work with the test user created by the server (`test@example.com` / `password123`)
- Some tests check for the existence of data before testing interactions (e.g., checking if posts/channels exist before testing edit/delete)
- Tests use conditional checks to handle both empty and populated states gracefully

