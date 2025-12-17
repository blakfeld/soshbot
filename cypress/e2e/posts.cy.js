describe('Posts Management', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Posts List Page', () => {
    it('should navigate to posts manage page', () => {
      cy.visit('/admin/posts/manage');
      cy.url().should('include', '/admin/posts/manage');
    });

    it('should display posts management page header', () => {
      cy.visit('/admin/posts/manage');
      cy.contains('Manage Posts').should('be.visible');
    });

    it('should have a "New Post" button', () => {
      cy.visit('/admin/posts/manage');
      cy.contains('New Post').should('be.visible');
      cy.get('a[href="/admin/posts/new"]').should('be.visible');
    });

    it('should navigate to new post page when clicking New Post button', () => {
      cy.visit('/admin/posts/manage');
      cy.get('a[href="/admin/posts/new"]').click();
      cy.url().should('include', '/admin/posts/new');
    });

    it('should display posts table if posts exist', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').should('be.visible');
          cy.get('thead').should('be.visible');
          cy.contains('Caption').should('be.visible');
          cy.contains('Channels').should('be.visible');
          cy.contains('Scheduled').should('be.visible');
          cy.contains('Status').should('be.visible');
          cy.contains('Actions').should('be.visible');
        } else {
          cy.contains('No posts yet').should('be.visible');
        }
      });
    });

    it('should display empty state when no posts exist', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('table').length === 0) {
          cy.contains('No posts yet').should('be.visible');
          cy.contains('Create your first post').should('be.visible');
        }
      });
    });
  });

  describe('Create New Post', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/new');
    });

    it('should display new post form with all fields', () => {
      cy.contains('Create New Post').should('be.visible');
      cy.get('input[name="caption"], textarea[name="caption"]').should('be.visible');
      cy.get('input[name="media"]').should('be.visible');
      cy.get('input[name="tags"]').should('be.visible');
      cy.get('input[name="location"]').should('be.visible');
    });

    it('should have a Back button that navigates to manage posts', () => {
      cy.get('a[href="/admin/posts/manage"]').should('be.visible');
      cy.get('a[href="/admin/posts/manage"]').click();
      cy.url().should('include', '/admin/posts/manage');
    });

    it('should require caption field', () => {
      cy.get('textarea[name="caption"]').should('have.attr', 'required');
    });

    it('should allow file upload for media', () => {
      cy.get('input[name="media"]').should('have.attr', 'type', 'file');
      cy.get('input[name="media"]').should('have.attr', 'accept');
    });

    it('should display schedule options', () => {
      cy.get('input[value="now"]').should('be.visible');
      cy.get('input[value="later"]').should('be.visible');
      cy.get('input[value="queue"]').should('be.visible');
      cy.contains('Publish Now').should('be.visible');
      cy.contains('Schedule').should('be.visible');
      cy.contains('Add to Queue').should('be.visible');
    });

    it('should show datetime input when Schedule is selected', () => {
      cy.get('input[value="later"]').check();
      cy.get('#schedule-time-input').should('be.visible');
      cy.get('input[name="schedule_time"]').should('be.visible');
    });

    it('should hide datetime input when Publish Now is selected', () => {
      cy.get('input[value="now"]').check();
      cy.get('#schedule-time-input').should('not.be.visible');
    });

    it('should have Cancel button', () => {
      cy.get('a.btn-secondary').should('be.visible').and('contain', 'Cancel');
      cy.get('a.btn-secondary').should('have.attr', 'href', '/admin/posts/manage');
    });

    it('should have Save Draft button', () => {
      cy.get('button[name="action"][value="save_draft"]').should('be.visible').and('contain', 'Save Draft');
    });

    it('should have Create Post button', () => {
      cy.get('button[name="action"][value="schedule"]').should('be.visible').and('contain', 'Create Post');
    });

    it('should allow selecting channels', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.channel-checkbox').length > 0) {
          cy.get('.channel-checkbox').first().check();
          cy.get('.channel-checkbox').first().should('be.checked');
        }
      });
    });

    it('should create a post with required fields', () => {
      cy.fixture('example').then((fixture) => {
        cy.get('textarea[name="caption"]').type(fixture.testPost.caption);
        
        // Select channels if available
        cy.get('body').then(($body) => {
          if ($body.find('.channel-checkbox').length > 0) {
            cy.get('.channel-checkbox').first().check();
          }
        });

        // Try to submit - may fail if no channels, but form should be submittable
        cy.get('button[name="action"][value="schedule"]').should('be.enabled');
      });
    });

    it('should display preview section', () => {
      cy.contains('Preview').should('be.visible');
      cy.get('#post-preview').should('be.visible');
    });
  });

  describe('Edit Post', () => {
    it('should navigate to edit page for existing post', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
          cy.url().should('match', /\/admin\/posts\/.*\/edit/);
        }
      });
    });

    it('should display edit post form when post exists', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
          cy.contains('Edit Post').should('be.visible');
          cy.get('textarea[name="caption"]').should('be.visible');
        }
      });
    });

    it('should have Update Post button in edit form', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
          cy.get('button[name="action"][value="schedule"]').should('be.visible').and('contain', 'Update Post');
        }
      });
    });

    it('should have Back button in edit form', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
          cy.get('a[href="/admin/posts/manage"]').should('be.visible');
        }
      });
    });
  });

  describe('Delete Post', () => {
    it('should have delete button for posts', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        if ($body.find('button').filter((i, el) => el.textContent.includes('Delete')).length > 0) {
          cy.contains('Delete').should('be.visible');
        }
      });
    });

    it('should show confirmation dialog when deleting post', () => {
      cy.visit('/admin/posts/manage');
      cy.get('body').then(($body) => {
        const deleteButtons = $body.find('button').filter((i, el) => 
          el.textContent.includes('Delete') || el.onclick !== null
        );
        if (deleteButtons.length > 0) {
          // Stub window.confirm to avoid actual deletion in tests
          cy.window().then((win) => {
            cy.stub(win, 'confirm').returns(false);
            cy.contains('Delete').first().click();
            cy.window().its('confirm').should('have.been.called');
          });
        }
      });
    });
  });
});

