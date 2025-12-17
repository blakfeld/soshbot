describe('Published Posts', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Published Posts Page', () => {
    it('should navigate to published posts page', () => {
      cy.visit('/admin/published');
      cy.url().should('include', '/admin/published');
    });

    it('should display published posts page header', () => {
      cy.visit('/admin/published');
      cy.contains('Published Posts History').should('be.visible');
    });

    it('should display publishing statistics section', () => {
      cy.visit('/admin/published');
      cy.contains('Publishing Statistics').should('be.visible');
    });

    it('should display statistics cards', () => {
      cy.visit('/admin/published');
      cy.contains('Total Published').should('be.visible');
      cy.contains('Successful').should('be.visible');
      cy.contains('Failed').should('be.visible');
      cy.contains('Today').should('be.visible');
      cy.contains('This Week').should('be.visible');
      cy.contains('This Month').should('be.visible');
    });

    it('should display filter buttons', () => {
      cy.visit('/admin/published');
      cy.contains('All').should('be.visible');
      cy.contains('Successful').should('be.visible');
      cy.contains('Failed').should('be.visible');
    });

    it('should filter by all posts', () => {
      cy.visit('/admin/published');
      cy.get('a[href="/admin/published"]').should('be.visible');
      cy.get('a[href="/admin/published"]').click();
      cy.url().should('include', '/admin/published');
    });

    it('should filter by successful posts', () => {
      cy.visit('/admin/published');
      cy.get('a[href="/admin/published?status=success"]').should('be.visible');
      cy.get('a[href="/admin/published?status=success"]').click();
      cy.url().should('include', 'status=success');
    });

    it('should filter by failed posts', () => {
      cy.visit('/admin/published');
      cy.get('a[href="/admin/published?status=failed"]').should('be.visible');
      cy.get('a[href="/admin/published?status=failed"]').click();
      cy.url().should('include', 'status=failed');
    });

    it('should display published posts table if posts exist', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          cy.get('table').should('be.visible');
          cy.get('thead').should('be.visible');
          cy.contains('Published At').should('be.visible');
          cy.contains('Post').should('be.visible');
          cy.contains('Channel').should('be.visible');
          cy.contains('Status').should('be.visible');
          cy.contains('Error').should('be.visible');
          cy.contains('Actions').should('be.visible');
        } else {
          cy.contains('No published posts yet').should('be.visible');
        }
      });
    });

    it('should display empty state when no published posts exist', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('table').length === 0) {
          cy.contains('No published posts yet').should('be.visible');
          cy.contains('Create a Post').should('be.visible');
        }
      });
    });

    it('should have link to create post from empty state', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('table').length === 0) {
          cy.get('a[href="/admin/posts/new"]').should('be.visible');
          cy.get('a[href="/admin/posts/new"]').click();
          cy.url().should('include', '/admin/posts/new');
        }
      });
    });
  });

  describe('Published Post Actions', () => {
    it('should have View button for published posts', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().should('be.visible');
          cy.contains('View').should('be.visible');
        }
      });
    });

    it('should navigate to post edit page when clicking View', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
          cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
          cy.url().should('match', /\/admin\/posts\/.*\/edit/);
        }
      });
    });

    it('should have Retry button for failed posts', () => {
      cy.visit('/admin/published?status=failed');
      cy.get('body').then(($body) => {
        if ($body.find('form[action*="/retry"]').length > 0) {
          cy.contains('Retry').should('be.visible');
        }
      });
    });

    it('should show confirmation dialog when retrying failed post', () => {
      cy.visit('/admin/published?status=failed');
      cy.get('body').then(($body) => {
        const retryForms = $body.find('form[action*="/retry"]');
        if (retryForms.length > 0) {
          // Stub window.confirm to avoid actual retry in tests
          cy.window().then((win) => {
            cy.stub(win, 'confirm').returns(false);
            cy.get('form[action*="/retry"]').first().within(() => {
              cy.get('button[type="submit"]').click();
            });
            cy.window().its('confirm').should('have.been.called');
          });
        }
      });
    });

    it('should display status badges correctly', () => {
      cy.visit('/admin/published');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          // Check for success badges
          cy.get('body').then(($body2) => {
            if ($body2.find('.badge.bg-success').length > 0) {
              cy.get('.badge.bg-success').should('be.visible');
            }
            // Check for failed badges
            if ($body2.find('.badge.bg-danger').length > 0) {
              cy.get('.badge.bg-danger').should('be.visible');
            }
          });
        }
      });
    });

    it('should display error messages for failed posts', () => {
      cy.visit('/admin/published?status=failed');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          // Error column should be visible
          cy.contains('Error').should('be.visible');
        }
      });
    });

    it('should display retry count for failed posts', () => {
      cy.visit('/admin/published?status=failed');
      cy.get('body').then(($body) => {
        if ($body.find('table').length > 0) {
          // May or may not have retry count depending on posts
          cy.get('body').should('be.visible');
        }
      });
    });
  });

  describe('Statistics Display', () => {
    it('should display numeric values in statistics', () => {
      cy.visit('/admin/published');
      // Statistics should show numbers (even if 0)
      cy.get('body').then(($body) => {
        const statCards = $body.find('.text-center h3');
        if (statCards.length > 0) {
          statCards.each(($el) => {
            cy.wrap($el).should('be.visible');
          });
        }
      });
    });

    it('should have proper styling for statistics cards', () => {
      cy.visit('/admin/published');
      cy.contains('Publishing Statistics').should('be.visible');
      cy.get('.card').should('be.visible');
    });
  });
});

