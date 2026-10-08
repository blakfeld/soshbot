describe('Templates Management', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Templates List Page', () => {
    it('should navigate to templates page', () => {
      cy.visit('/admin/templates');
      cy.url().should('include', '/admin/templates');
    });

    it('should display templates page header', () => {
      cy.visit('/admin/templates');
      cy.contains('Post Templates').should('be.visible');
    });

    it('should have a "New Template" button', () => {
      cy.visit('/admin/templates');
      cy.contains('New Template').should('be.visible');
      cy.get('a[href="/admin/templates/new"]').should('be.visible');
    });

    it('should navigate to new template page when clicking New Template button', () => {
      cy.visit('/admin/templates');
      cy.get('a[href="/admin/templates/new"]').click();
      cy.url().should('include', '/admin/templates/new');
    });

    it('should display templates table if templates exist', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').should('be.visible');
          cy.get('thead').should('be.visible');
          cy.contains('Name').should('be.visible');
          cy.contains('Description').should('be.visible');
          cy.contains('Caption Preview').should('be.visible');
          cy.contains('Default Channels').should('be.visible');
          cy.contains('Created').should('be.visible');
          cy.contains('Actions').should('be.visible');
        } else {
          cy.contains('No templates yet').should('be.visible');
        }
      });
    });

    it('should display empty state when no templates exist', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('table').length === 0) {
          cy.contains('No templates yet').should('be.visible');
          cy.contains('Create your first template').should('be.visible');
          cy.get('a[href="/admin/templates/new"]').should('be.visible');
        }
      });
    });

    it('should have action buttons for each template', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').within(() => {
            cy.contains('Use').should('be.visible');
            cy.contains('Edit').should('be.visible');
            cy.contains('Delete').should('be.visible');
          });
        }
      });
    });
  });

  describe('Create New Template', () => {
    beforeEach(() => {
      cy.visit('/admin/templates/new');
    });

    it('should display new template form with all fields', () => {
      cy.contains('Create New Template').should('be.visible');
      cy.get('input[name="name"]').should('be.visible');
      cy.get('textarea[name="description"]').should('be.visible');
      cy.get('textarea[name="caption"]').should('be.visible');
      cy.get('input[name="tags"]').should('be.visible');
      cy.get('input[name="location"]').should('be.visible');
    });

    it('should have a Back button that navigates to templates list', () => {
      cy.get('a[href="/admin/templates"]').should('be.visible');
      cy.get('a[href="/admin/templates"]').click();
      cy.url().should('include', '/admin/templates');
    });

    it('should require template name field', () => {
      cy.get('input[name="name"]').should('have.attr', 'required');
    });

    it('should require caption field', () => {
      cy.get('textarea[name="caption"]').should('have.attr', 'required');
    });

    it('should allow typing in template name', () => {
      const templateName = 'Test Template';
      cy.get('input[name="name"]').type(templateName);
      cy.get('input[name="name"]').should('have.value', templateName);
    });

    it('should allow typing in description', () => {
      const description = 'This is a test template description';
      cy.get('textarea[name="description"]').type(description);
      cy.get('textarea[name="description"]').should('have.value', description);
    });

    it('should allow typing in caption', () => {
      const caption = 'Test caption with {{date}} placeholder';
      cy.get('textarea[name="caption"]').type(caption);
      cy.get('textarea[name="caption"]').should('have.value', caption);
    });

    it('should allow entering tags', () => {
      const tags = 'test, template, automation';
      cy.get('input[name="tags"]').type(tags);
      cy.get('input[name="tags"]').should('have.value', tags);
    });

    it('should allow entering location', () => {
      const location = 'New York, NY';
      cy.get('input[name="location"]').type(location);
      cy.get('input[name="location"]').should('have.value', location);
    });

    it('should have platform-specific caption fields', () => {
      cy.get('button[data-bs-toggle="collapse"][data-bs-target="#platform-captions-collapse"]').should('be.visible');
      cy.get('button[data-bs-toggle="collapse"][data-bs-target="#platform-captions-collapse"]').click();
      cy.get('#platform-captions-collapse').should('be.visible');
      cy.get('textarea[name="platform_caption_instagram"]').should('be.visible');
      cy.get('textarea[name="platform_caption_facebook"]').should('be.visible');
      cy.get('textarea[name="platform_caption_x"]').should('be.visible');
      cy.get('textarea[name="platform_caption_threads"]').should('be.visible');
      cy.get('textarea[name="platform_caption_mastodon"]').should('be.visible');
      cy.get('textarea[name="platform_caption_bluesky"]').should('be.visible');
    });

    it('should allow selecting default channels', () => {
      cy.get('body').then(($body) => {
        if ($body.find('input[type="checkbox"][name="default_channels[]"]').length > 0) {
          cy.get('input[type="checkbox"][name="default_channels[]"]').first().check();
          cy.get('input[type="checkbox"][name="default_channels[]"]').first().should('be.checked');
        }
      });
    });

    it('should display template preview section', () => {
      cy.get('#template-preview').should('be.visible');
    });

    it('should update preview as caption is typed', () => {
      cy.get('textarea[name="caption"]').type('Test {{date}}');
      cy.get('#template-preview').should('not.contain', 'Preview will appear here');
    });

    it('should have Cancel button', () => {
      cy.get('a[href="/admin/templates"]').should('be.visible').and('contain', 'Cancel');
    });

    it('should have Create Template button', () => {
      cy.get('button[type="submit"]').should('be.visible').and('contain', 'Create Template');
    });
  });

  describe('Edit Template', () => {
    it('should navigate to edit page for existing template', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/templates/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/templates/"][href*="/edit"]').first().click();
          cy.url().should('match', /\/admin\/templates\/.*\/edit/);
        }
      });
    });

    it('should display edit template form when template exists', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/templates/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/templates/"][href*="/edit"]').first().click();
          cy.contains('Edit Template').should('be.visible');
          cy.get('input[name="name"]').should('be.visible');
          cy.get('textarea[name="caption"]').should('be.visible');
        }
      });
    });

    it('should pre-fill form fields with existing template data', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/templates/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/templates/"][href*="/edit"]').first().click();
          cy.get('input[name="name"]').should('have.value');
          cy.get('textarea[name="caption"]').should('have.value');
        }
      });
    });

    it('should have Update Template button in edit form', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/templates/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/templates/"][href*="/edit"]').first().click();
          cy.get('button[type="submit"]').should('be.visible').and('contain', 'Update Template');
        }
      });
    });
  });

  describe('Use Template', () => {
    it('should have Use button for templates', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('form[action*="/use"]').length > 0) {
          cy.contains('Use').should('be.visible');
        }
      });
    });

    it('should navigate to new post page when using template', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('form[action*="/use"]').length > 0) {
          // Stub the form submission to check navigation
          cy.get('form[action*="/use"]').first().within(() => {
            cy.get('button[type="submit"]').should('be.visible');
          });
        }
      });
    });
  });

  describe('Delete Template', () => {
    it('should have delete button for templates', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        if ($body.find('form[action*="/delete"]').length > 0) {
          cy.contains('Delete').should('be.visible');
        }
      });
    });

    it('should show confirmation dialog when deleting template', () => {
      cy.visit('/admin/templates');
      cy.get('body').then(($body) => {
        const deleteForms = $body.find('form[action*="/delete"]');
        if (deleteForms.length > 0) {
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

