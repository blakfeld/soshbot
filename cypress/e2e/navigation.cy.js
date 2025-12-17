describe('Navigation and Dashboard', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Navbar Navigation', () => {
    it('should display navbar with all navigation links', () => {
      cy.get('.navbar-brand').should('contain', 'SoshBot');
      cy.contains('Publish').should('be.visible');
      cy.contains('New Post').should('be.visible');
      cy.contains('Published').should('be.visible');
      cy.get('button.dropdown-toggle').should('be.visible');
    });

    it('should navigate to admin dashboard when clicking Publish', () => {
      cy.contains('Publish').click();
      cy.url().should('include', '/admin');
    });

    it('should navigate to new post page when clicking New Post', () => {
      cy.contains('New Post').click();
      cy.url().should('include', '/admin/posts/new');
    });

    it('should navigate to published posts page when clicking Published', () => {
      cy.contains('Published').click();
      cy.url().should('include', '/admin/published');
    });

    it('should display user dropdown menu', () => {
      cy.get('button.dropdown-toggle').click();
      cy.contains('Settings').should('be.visible');
      cy.contains('Logout').should('be.visible');
    });
  });

  describe('Admin Dashboard', () => {
    it('should load admin dashboard successfully', () => {
      cy.visit('/admin');
      cy.get('body').should('be.visible');
      cy.url().should('include', '/admin');
    });

    it('should display page content', () => {
      cy.visit('/admin');
      cy.waitForPageLoad();
      // Dashboard should have some content
      cy.get('body').should('not.be.empty');
    });
  });

  describe('Sidebar Navigation', () => {
    it('should display channels sidebar', () => {
      cy.visit('/admin');
      cy.get('#sidebar').should('be.visible');
    });

    it('should navigate to channel pages from sidebar', () => {
      cy.visit('/admin');
      // If channels exist, click on one
      cy.get('body').then(($body) => {
        if ($body.find('a[href*="/admin/channels/"]').length > 0) {
          cy.get('a[href*="/admin/channels/"]').first().click();
          cy.url().should('include', '/admin/channels/');
        }
      });
    });
  });
});

