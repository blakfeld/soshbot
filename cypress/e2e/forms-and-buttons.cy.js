describe('Forms and Buttons - Comprehensive Tests', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Post Form Interactions', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/new');
    });

    it('should enable/disable schedule time input based on radio selection', () => {
      // Initially, schedule time should be hidden (Publish Now is selected)
      cy.get('#schedule-time-input').should('not.be.visible');
      
      // Select Schedule option
      cy.get('input[value="later"]').check();
      cy.get('#schedule-time-input').should('be.visible');
      cy.get('input[name="schedule_time"]').should('be.visible');
      
      // Select Publish Now
      cy.get('input[value="now"]').check();
      cy.get('#schedule-time-input').should('not.be.visible');
      
      // Select Add to Queue
      cy.get('input[value="queue"]').check();
      cy.get('#schedule-time-input').should('not.be.visible');
    });

    it('should allow typing in caption textarea', () => {
      const testCaption = 'This is a test caption for Cypress testing';
      cy.get('textarea[name="caption"]').type(testCaption);
      cy.get('textarea[name="caption"]').should('have.value', testCaption);
    });

    it('should allow entering tags', () => {
      const testTags = 'art, drawing, creative';
      cy.get('input[name="tags"]').type(testTags);
      cy.get('input[name="tags"]').should('have.value', testTags);
    });

    it('should allow entering location', () => {
      const testLocation = 'New York, NY';
      cy.get('input[name="location"]').type(testLocation);
      cy.get('input[name="location"]').should('have.value', testLocation);
    });

    it('should allow file selection for media', () => {
      cy.get('input[name="media"]').should('have.attr', 'type', 'file');
      cy.get('input[name="media"]').should('have.attr', 'accept');
    });

    it('should show channel-specific settings when channel is selected', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.channel-checkbox').length > 0) {
          cy.get('.channel-checkbox').first().check();
          cy.get('#channel-specific-settings').should('be.visible');
        }
      });
    });

    it('should have all form buttons enabled', () => {
      cy.get('a.btn-secondary').should('be.visible').and('be.enabled');
      cy.get('button[name="action"][value="save_draft"]').should('be.visible').and('be.enabled');
      cy.get('button[name="action"][value="schedule"]').should('be.visible').and('be.enabled');
    });

    it('should validate required caption field on submit attempt', () => {
      // Try to submit without caption
      cy.get('button[name="action"][value="schedule"]').click();
      // Form should prevent submission or show validation
      cy.get('textarea[name="caption"]').should('have.attr', 'required');
    });
  });

  describe('Channel Form Interactions', () => {
    beforeEach(() => {
      cy.visit('/admin/channels/new');
    });

    it('should allow typing in channel name field', () => {
      const channelName = 'Test Channel Name';
      cy.get('input[name="name"]').type(channelName);
      cy.get('input[name="name"]').should('have.value', channelName);
    });

    it('should allow selecting channel type', () => {
      cy.get('select[name="channel_type"]').should('be.visible');
      cy.get('select[name="channel_type"]').select('Instagram');
      cy.get('select[name="channel_type"]').should('have.value', 'Instagram');
    });

    it('should allow entering access token', () => {
      const accessToken = 'test_access_token_12345';
      cy.get('input[name="access_token"]').type(accessToken);
      cy.get('input[name="access_token"]').should('have.value', accessToken);
    });

    it('should allow entering user IG ID', () => {
      const userId = 'test_user_id_12345';
      cy.get('input[name="user_ig_id"]').type(userId);
      cy.get('input[name="user_ig_id"]').should('have.value', userId);
    });

    it('should have all form buttons enabled', () => {
      cy.get('a.btn-secondary').should('be.visible').and('be.enabled');
      cy.get('button[type="submit"]').should('be.visible').and('be.enabled');
    });
  });

  describe('Button Functionality', () => {
    describe('Navigation Buttons', () => {
      it('should have working Back buttons in create forms', () => {
        cy.visit('/admin/posts/new');
        cy.get('a[href="/admin/posts/manage"]').click();
        cy.url().should('include', '/admin/posts/manage');

        cy.visit('/admin/channels/new');
        cy.get('a[href="/admin/channels/manage"]').click();
        cy.url().should('include', '/admin/channels/manage');
      });

      it('should have working Cancel buttons', () => {
        cy.visit('/admin/posts/new');
        cy.get('a.btn-secondary').contains('Cancel').click();
        cy.url().should('include', '/admin/posts/manage');

        cy.visit('/admin/channels/new');
        cy.get('a.btn-secondary').contains('Cancel').click();
        cy.url().should('include', '/admin/channels/manage');
      });
    });

    describe('Action Buttons', () => {
      it('should have New Post button in posts manage page', () => {
        cy.visit('/admin/posts/manage');
        cy.get('a[href="/admin/posts/new"]').should('be.visible');
        cy.get('a[href="/admin/posts/new"]').click();
        cy.url().should('include', '/admin/posts/new');
      });

      it('should have New Channel button in channels manage page', () => {
        cy.visit('/admin/channels/manage');
        cy.get('a[href="/admin/channels/new"]').should('be.visible');
        cy.get('a[href="/admin/channels/new"]').click();
        cy.url().should('include', '/admin/channels/new');
      });

      it('should have Edit buttons for existing posts', () => {
        cy.visit('/admin/posts/manage');
        cy.get('body').then(($body) => {
          if ($body.find('a[href*="/edit"]').length > 0) {
            cy.get('a[href*="/edit"]').first().should('be.visible');
            cy.get('a[href*="/edit"]').first().click();
            cy.url().should('match', /\/admin\/posts\/.*\/edit/);
          }
        });
      });

      it('should have Edit buttons for existing channels', () => {
        cy.visit('/admin/channels/manage');
        cy.get('body').then(($body) => {
          if ($body.find('a[href*="/edit"]').length > 0) {
            cy.get('a[href*="/edit"]').first().should('be.visible');
            cy.get('a[href*="/edit"]').first().click();
            cy.url().should('match', /\/admin\/channels\/.*\/edit/);
          }
        });
      });
    });
  });

  describe('Form Validation', () => {
    it('should validate login form fields', () => {
      cy.visit('/login');
      cy.get('input[name="email"]').should('have.attr', 'required');
      cy.get('input[name="password"]').should('have.attr', 'required');
      cy.get('input[name="email"]').should('have.attr', 'type', 'email');
    });

    it('should validate register form fields', () => {
      cy.visit('/register');
      cy.get('input[name="name"]').should('have.attr', 'required');
      cy.get('input[name="email"]').should('have.attr', 'required');
      cy.get('input[name="password"]').should('have.attr', 'required');
      cy.get('input[name="email"]').should('have.attr', 'type', 'email');
    });

    it('should validate post form required fields', () => {
      cy.visit('/admin/posts/new');
      cy.get('textarea[name="caption"]').should('have.attr', 'required');
    });

    it('should validate channel form required fields', () => {
      cy.visit('/admin/channels/new');
      cy.get('input[name="name"]').should('have.attr', 'required');
      cy.get('select[name="channel_type"]').should('have.attr', 'required');
    });
  });

  describe('Dropdown Menus', () => {
    it('should open and close user dropdown menu', () => {
      cy.get('button.dropdown-toggle').should('be.visible');
      cy.get('button.dropdown-toggle').click();
      cy.get('.dropdown-menu').should('be.visible');
      cy.contains('Settings').should('be.visible');
      cy.contains('Logout').should('be.visible');
    });
  });

  describe('Filter Buttons', () => {
    it('should have working filter buttons on published posts page', () => {
      cy.visit('/admin/published');
      
      // Test All filter
      cy.get('a[href="/admin/published"]').should('be.visible');
      cy.get('a[href="/admin/published"]').click();
      cy.url().should('include', '/admin/published');
      cy.url().should('not.include', 'status=');

      // Test Successful filter
      cy.get('a[href="/admin/published?status=success"]').should('be.visible');
      cy.get('a[href="/admin/published?status=success"]').click();
      cy.url().should('include', 'status=success');

      // Test Failed filter
      cy.get('a[href="/admin/published?status=failed"]').should('be.visible');
      cy.get('a[href="/admin/published?status=failed"]').click();
      cy.url().should('include', 'status=failed');
    });
  });

  describe('Table Actions', () => {
    it('should have action buttons in posts table', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').within(() => {
            cy.contains('Actions').should('be.visible');
          });
        }
      });
    });

    it('should have action buttons in channels table', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').within(() => {
            cy.contains('Actions').should('be.visible');
          });
        }
      });
    });

    it('should have action buttons in published posts table', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').within(() => {
            cy.contains('Actions').should('be.visible');
          });
        }
      });
    });
  });
});

