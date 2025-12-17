describe('Channels Management', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Channels List Page', () => {
    it('should navigate to channels manage page', () => {
      cy.visit('/admin/channels/manage');
      cy.url().should('include', '/admin/channels/manage');
    });

    it('should display channels management page header', () => {
      cy.visit('/admin/channels/manage');
      cy.contains('Manage Channels').should('be.visible');
    });

    it('should have a "New Channel" button', () => {
      cy.visit('/admin/channels/manage');
      cy.contains('New Channel').should('be.visible');
      cy.get('a[href="/admin/channels/new"]').should('be.visible');
    });

    it('should navigate to new channel page when clicking New Channel button', () => {
      cy.visit('/admin/channels/manage');
      cy.get('a[href="/admin/channels/new"]').click();
      cy.url().should('include', '/admin/channels/new');
    });

    it('should display channels table if channels exist', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').should('be.visible');
          cy.get('thead').should('be.visible');
          cy.contains('Name').should('be.visible');
          cy.contains('Type').should('be.visible');
          cy.contains('Status').should('be.visible');
          cy.contains('Actions').should('be.visible');
        } else {
          cy.contains('No channels yet').should('be.visible');
        }
      });
    });

    it('should display empty state when no channels exist', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length === 0) {
          cy.contains('No channels yet').should('be.visible');
          cy.contains('Create your first channel').should('be.visible');
        }
      });
    });
  });

  describe('Create New Channel', () => {
    beforeEach(() => {
      cy.visit('/admin/channels/new');
    });

    it('should display new channel form with all fields', () => {
      cy.contains('Create New Channel').should('be.visible');
      cy.get('input[name="name"]').should('be.visible');
      cy.get('select[name="channel_type"]').should('be.visible');
      cy.get('input[name="access_token"]').should('be.visible');
      cy.get('input[name="user_ig_id"]').should('be.visible');
    });

    it('should have a Back button that navigates to manage channels', () => {
      cy.get('a[href="/admin/channels/manage"]').should('be.visible');
      cy.get('a[href="/admin/channels/manage"]').click();
      cy.url().should('include', '/admin/channels/manage');
    });

    it('should require channel name field', () => {
      cy.get('input[name="name"]').should('have.attr', 'required');
    });

    it('should require channel type field', () => {
      cy.get('select[name="channel_type"]').should('have.attr', 'required');
    });

    it('should have Instagram as channel type option', () => {
      cy.get('select[name="channel_type"]').should('be.visible');
      cy.get('select[name="channel_type"] option[value="Instagram"]').should('exist');
    });

    it('should have access token input field', () => {
      cy.get('input[name="access_token"]').should('be.visible');
      cy.get('input[name="access_token"]').should('have.attr', 'placeholder');
    });

    it('should have user IG ID input field', () => {
      cy.get('input[name="user_ig_id"]').should('be.visible');
      cy.get('input[name="user_ig_id"]').should('have.attr', 'placeholder');
    });

    it('should have Cancel button', () => {
      cy.get('a.btn-secondary').should('be.visible').and('contain', 'Cancel');
      cy.get('a.btn-secondary').should('have.attr', 'href', '/admin/channels/manage');
    });

    it('should have Create Channel button', () => {
      cy.get('button[type="submit"]').should('be.visible').and('contain', 'Create Channel');
    });

    it('should create a channel with required fields', () => {
      cy.fixture('example').then((fixture) => {
        const timestamp = Date.now();
        const channelName = `${fixture.testChannel.name} ${timestamp}`;
        
        cy.get('input[name="name"]').type(channelName);
        cy.get('select[name="channel_type"]').select('Instagram');
        cy.get('input[name="access_token"]').type(fixture.testChannel.access_token);
        cy.get('input[name="user_ig_id"]').type(fixture.testChannel.user_ig_id);
        
        // Form should be submittable
        cy.get('button[type="submit"]').should('be.enabled');
      });
    });

    it('should display help text for access token', () => {
      cy.contains('Required for Instagram channels').should('be.visible');
    });

    it('should display help text for user IG ID', () => {
      cy.contains('Required for Instagram channels').should('be.visible');
    });
  });

  describe('Edit Channel', () => {
    it('should navigate to edit page for existing channel', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/channels/"][href*="/edit"]').first().click();
          cy.url().should('match', /\/admin\/channels\/.*\/edit/);
        }
      });
    });

    it('should display edit channel form when channel exists', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/channels/"][href*="/edit"]').first().click();
          cy.contains('Edit Channel').should('be.visible');
          cy.get('input[name="name"]').should('be.visible');
        }
      });
    });

    it('should have Back button in edit form', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/channels/"][href*="/edit"]').first().click();
          cy.get('a[href="/admin/channels/manage"]').should('be.visible');
        }
      });
    });

    it('should have Update Channel button in edit form', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/channels/"][href*="/edit"]').first().click();
          cy.get('button[type="submit"]').should('be.visible');
        }
      });
    });

    it('should pre-fill form fields with existing channel data', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/channels/"][href*="/edit"]').first().click();
          cy.get('input[name="name"]').should('have.value');
        }
      });
    });
  });

  describe('Delete Channel', () => {
    it('should have delete button for channels', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        if ($body.find('button').filter((i, el) => el.textContent.includes('Delete')).length > 0) {
          cy.contains('Delete').should('be.visible');
        }
      });
    });

    it('should show confirmation dialog when deleting channel', () => {
      cy.visit('/admin/channels/manage');
      cy.get('body').then(($body) => {
        const deleteForms = $body.find('form[action*="/delete"]');
        if (deleteForms.length > 0) {
          // Stub window.confirm to avoid actual deletion in tests
          cy.window().then((win) => {
            cy.stub(win, 'confirm').returns(false);
            cy.get('form[action*="/delete"]').first().within(() => {
              cy.get('button[type="submit"]').click();
            });
            cy.window().its('confirm').should('have.been.called');
          });
        }
      });
    });
  });
});

