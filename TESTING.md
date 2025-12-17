# Testing Guide

This project includes comprehensive Cypress end-to-end tests for all UI components.

## Quick Start

1. **Install dependencies:**
   ```bash
   npm install
   ```

2. **Start the application server:**
   ```bash
   cargo run --bin server
   ```
   The server should be running on `http://localhost:3000`

3. **Run tests:**
   ```bash
   # Interactive mode (opens Cypress GUI)
   npm run cypress:open

   # Headless mode (runs all tests)
   npm run cypress:run
   ```

## Test Coverage

### ✅ Authentication Tests (`auth.cy.js`)
- Login page form validation
- Register page form validation
- Successful login/logout
- Invalid credentials handling
- Field requirements

### ✅ Navigation Tests (`navigation.cy.js`)
- Navbar links (Publish, New Post, Published)
- User dropdown menu
- Sidebar navigation
- Admin dashboard loading

### ✅ Posts Management Tests (`posts.cy.js`)
- Posts list page (empty and populated states)
- Create new post form
- Edit existing post
- Delete post with confirmation
- Form fields and validation
- Schedule options (Publish Now, Schedule, Add to Queue)
- Channel selection
- Media upload

### ✅ Channels Management Tests (`channels.cy.js`)
- Channels list page (empty and populated states)
- Create new channel form
- Edit existing channel
- Delete channel with confirmation
- Form fields and validation
- Instagram channel configuration

### ✅ Published Posts Tests (`published-posts.cy.js`)
- Published posts list
- Statistics display (Total, Successful, Failed, Today, This Week, This Month)
- Filter buttons (All, Successful, Failed)
- View published post
- Retry failed posts
- Status badges

### ✅ Forms and Buttons Tests (`forms-and-buttons.cy.js`)
- Form field interactions
- Button functionality
- Form validation
- Dropdown menus
- Table actions
- Navigation buttons

## Test Data

Default test user (created automatically by server):
- Email: `test@example.com`
- Password: `password123`

Test data fixtures are in `cypress/fixtures/example.json`.

## Custom Commands

- `cy.login(email, password)` - Log in a user
- `cy.logout()` - Log out the current user
- `cy.waitForPageLoad()` - Wait for page to fully load

## Configuration

- Base URL: `http://localhost:3000` (configured in `cypress.config.js`)
- Viewport: 1280x720
- Video recording: Enabled
- Screenshots on failure: Enabled

## Notes

- Tests are designed to work with both empty and populated database states
- Some tests check for data existence before testing interactions
- Tests use conditional checks to handle different UI states gracefully
- All form validations are tested
- All buttons and navigation links are tested
- Delete and retry actions use confirmation dialogs (stubbed in tests)

## Troubleshooting

**Tests fail with connection errors:**
- Make sure the server is running on `http://localhost:3000`
- Check that the port matches in `cypress.config.js`

**Login fails:**
- Ensure the test user exists (created automatically by server)
- Check database is accessible

**Tests timeout:**
- Increase `defaultCommandTimeout` in `cypress.config.js` if needed
- Check server response times

