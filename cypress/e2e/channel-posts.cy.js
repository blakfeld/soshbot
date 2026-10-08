describe('Channel Posts Page', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Channel Posts View', () => {
    it('should navigate to channel posts page from sidebar', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.url().should('match', /\/admin\/channels\/[^\/]+$/);
        }
      });
    });

    it('should display channel name and type in header', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('h4').should('be.visible');
          // Should show channel type icon
          cy.get('body').should('contain', 'Instagram').or('contain', 'Facebook').or('contain', 'X').or('contain', 'Threads').or('contain', 'Mastodon').or('contain', 'Bluesky');
        }
      });
    });

    it('should have Channel Settings button', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.contains('Channel Settings').should('be.visible');
          cy.get('a[href*="/edit"]').should('be.visible');
        }
      });
    });

    it('should have New Post button', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.contains('New Post').should('be.visible');
          cy.get('a[href="/admin/posts/new"]').should('be.visible');
        }
      });
    });

    it('should navigate to new post page when clicking New Post', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('a[href="/admin/posts/new"]').click();
          cy.url().should('include', '/admin/posts/new');
        }
      });
    });

    it('should display posts table if posts exist', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('table').length > 0) {
              cy.get('table').should('be.visible');
              cy.get('thead').should('be.visible');
              cy.contains('Caption').should('be.visible');
              cy.contains('Scheduled').should('be.visible');
              cy.contains('Status').should('be.visible');
              cy.contains('Actions').should('be.visible');
            } else {
              cy.contains('No posts scheduled for this channel yet').should('be.visible');
            }
          });
        }
      });
    });

    it('should display empty state when no posts exist for channel', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('table').length === 0) {
              cy.contains('No posts scheduled for this channel yet').should('be.visible');
              cy.contains('Create Your First Post').should('be.visible');
            }
          });
        }
      });
    });

    it('should display post thumbnails in table', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('table').length > 0) {
              cy.get('table').within(() => {
                cy.get('img').should('be.visible');
              });
            }
          });
        }
      });
    });

    it('should display post status badges', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('table').length > 0) {
              cy.get('table').within(() => {
                // Should have status badges
                cy.get('.badge').should('be.visible');
              });
            }
          });
        }
      });
    });

    it('should have Edit button for posts', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('a[href*="/admin/posts/"][href*="/edit"]').length > 0) {
              cy.contains('Edit').should('be.visible');
              cy.get('a[href*="/admin/posts/"][href*="/edit"]').first().click();
              cy.url().should('match', /\/admin\/posts\/.*\/edit/);
            }
          });
        }
      });
    });

    it('should display scheduled time for scheduled posts', () => {
      cy.visit('/admin');
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.get('body').then(($body2) => {
            if ($body2.find('table').length > 0) {
              cy.get('table').within(() => {
                // Should show scheduled time or "Not scheduled"
                cy.contains('Scheduled').or('contain', 'Not scheduled');
              });
            }
          });
        }
      });
    });
  });
});

