describe('Authentication', () => {
  beforeEach(() => {
    cy.visit('/');
  });

  describe('Login Page', () => {
    it('should display login form with all required fields', () => {
      cy.visit('/login');
      cy.get('h4').should('contain', 'Login');
      cy.get('input[name="email"]').should('be.visible');
      cy.get('input[name="password"]').should('be.visible');
      cy.get('button[type="submit"]').should('be.visible').and('contain', 'Login');
    });

    it('should have a link to register page', () => {
      cy.visit('/login');
      cy.get('a[href="/register"]').should('be.visible').and('contain', "Don't have an account? Register");
    });

    it('should successfully login with valid credentials', () => {
      cy.fixture('example').then((fixture) => {
        cy.visit('/login');
        cy.get('input[name="email"]').type(fixture.testUser.email);
        cy.get('input[name="password"]').type(fixture.testUser.password);
        cy.get('button[type="submit"]').click();
        cy.url().should('include', '/admin');
        cy.get('.navbar-brand').should('contain', 'SoshBot');
      });
    });

    it('should show error with invalid credentials', () => {
      cy.visit('/login');
      cy.get('input[name="email"]').type('invalid@example.com');
      cy.get('input[name="password"]').type('wrongpassword');
      cy.get('button[type="submit"]').click();
      // The app should stay on login page or show error
      cy.url().should('include', '/login');
    });

    it('should require email field', () => {
      cy.visit('/login');
      cy.get('input[name="email"]').should('have.attr', 'required');
    });

    it('should require password field', () => {
      cy.visit('/login');
      cy.get('input[name="password"]').should('have.attr', 'required');
    });

    it('should validate email format', () => {
      cy.visit('/login');
      cy.get('input[name="email"]').type('notanemail');
      cy.get('input[name="email"]').should('have.attr', 'type', 'email');
    });
  });

  describe('Register Page', () => {
    it('should display register form with all required fields', () => {
      cy.visit('/register');
      cy.get('h4').should('contain', 'Register');
      cy.get('input[name="name"]').should('be.visible');
      cy.get('input[name="email"]').should('be.visible');
      cy.get('input[name="password"]').should('be.visible');
      cy.get('button[type="submit"]').should('be.visible').and('contain', 'Register');
    });

    it('should require name field', () => {
      cy.visit('/register');
      cy.get('input[name="name"]').should('have.attr', 'required');
    });

    it('should require email field', () => {
      cy.visit('/register');
      cy.get('input[name="email"]').should('have.attr', 'required');
    });

    it('should require password field', () => {
      cy.visit('/register');
      cy.get('input[name="password"]').should('have.attr', 'required');
    });

    it('should validate email format', () => {
      cy.visit('/register');
      cy.get('input[name="email"]').should('have.attr', 'type', 'email');
    });

    it('should successfully register a new user', () => {
      cy.fixture('example').then((fixture) => {
        const timestamp = Date.now();
        const uniqueEmail = `test${timestamp}@example.com`;
        
        cy.visit('/register');
        cy.get('input[name="name"]').type(fixture.newUser.name);
        cy.get('input[name="email"]').type(uniqueEmail);
        cy.get('input[name="password"]').type(fixture.newUser.password);
        cy.get('button[type="submit"]').click();
        // After registration, should redirect to login or admin
        cy.url().should('satisfy', (url) => {
          return url.includes('/login') || url.includes('/admin');
        });
      });
    });
  });

  describe('Logout', () => {
    beforeEach(() => {
      cy.login();
    });

    it('should have logout link in navbar dropdown', () => {
      cy.get('button.dropdown-toggle').should('be.visible');
      cy.get('button.dropdown-toggle').click();
      cy.contains('Logout').should('be.visible');
    });

    it('should successfully logout', () => {
      cy.logout();
      cy.url().should('include', '/login');
    });

    it('should redirect to login after logout', () => {
      cy.visit('/admin');
      cy.logout();
      // Try to access admin page - should redirect to login
      cy.visit('/admin');
      cy.url().should('include', '/login');
    });
  });
});

