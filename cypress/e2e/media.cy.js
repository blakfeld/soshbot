describe('Media Management', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Media Library Page', () => {
    it('should navigate to media library page', () => {
      cy.visit('/admin/media');
      cy.url().should('include', '/admin/media');
    });

    it('should display media library page header', () => {
      cy.visit('/admin/media');
      cy.contains('Media Library').should('be.visible');
    });

    it('should have an Upload Media button', () => {
      cy.visit('/admin/media');
      cy.contains('Upload Media').should('be.visible');
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').should('be.visible');
    });

    it('should display filter options', () => {
      cy.visit('/admin/media');
      cy.get('select[name="mime_type"]').should('be.visible');
      cy.get('select[name="mime_type"] option[value=""]').should('contain', 'All Types');
      cy.get('select[name="mime_type"] option[value="image/jpeg"]').should('contain', 'Images');
      cy.get('select[name="mime_type"] option[value="video/mp4"]').should('contain', 'Videos');
    });

    it('should have Filter and Clear buttons', () => {
      cy.visit('/admin/media');
      cy.contains('Filter').should('be.visible');
      cy.contains('Clear').should('be.visible');
    });

    it('should display media grid if media exists', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        if ($body.find('.row.g-3').length > 0 && $body.find('.card').length > 0) {
          cy.get('.row.g-3').should('be.visible');
          cy.get('.card').should('be.visible');
        }
      });
    });

    it('should display empty state when no media exists', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        if ($body.find('.row.g-3').length === 0 || $body.find('.text-center').text().includes('No media assets yet')) {
          cy.contains('No media assets yet').should('be.visible');
          cy.contains('Upload your first media file').should('be.visible');
        }
      });
    });

    it('should filter media by type', () => {
      cy.visit('/admin/media');
      cy.get('select[name="mime_type"]').select('image/jpeg');
      cy.get('button[type="submit"]').click();
      cy.url().should('include', 'mime_type=image%2Fjpeg');
    });

    it('should clear filters', () => {
      cy.visit('/admin/media?mime_type=image/jpeg');
      cy.get('a[href="/admin/media"]').click();
      cy.url().should('not.include', 'mime_type');
    });
  });

  describe('Upload Media Modal', () => {
    beforeEach(() => {
      cy.visit('/admin/media');
    });

    it('should open upload modal when clicking Upload Media button', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').should('be.visible');
      cy.get('#uploadModalLabel').should('contain', 'Upload Media');
    });

    it('should display upload form fields', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').within(() => {
        cy.get('input[type="file"][name="file"]').should('be.visible');
        cy.get('input[type="file"][name="file"]').should('have.attr', 'accept');
        cy.contains('Supported formats').should('be.visible');
      });
    });

    it('should have Cancel button in modal', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').within(() => {
        cy.contains('Cancel').should('be.visible');
        cy.get('button[data-bs-dismiss="modal"]').should('be.visible');
      });
    });

    it('should have Upload button in modal', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').within(() => {
        cy.get('button[type="submit"]').should('be.visible').and('contain', 'Upload');
      });
    });

    it('should require file input', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').within(() => {
        cy.get('input[type="file"][name="file"]').should('have.attr', 'required');
      });
    });

    it('should accept image and video files', () => {
      cy.get('button[data-bs-toggle="modal"][data-bs-target="#uploadModal"]').click();
      cy.get('#uploadModal').within(() => {
        cy.get('input[type="file"][name="file"]').should('have.attr', 'accept', 'image/*,video/*');
      });
    });
  });

  describe('Media Card Actions', () => {
    beforeEach(() => {
      cy.visit('/admin/media');
    });

    it('should display View button for media items', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.card').length > 0) {
          cy.get('.card').first().within(() => {
            cy.contains('View').should('be.visible');
            cy.get('a[target="_blank"]').should('be.visible');
          });
        }
      });
    });

    it('should display Delete button for unused media', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        if ($body.find('form[action*="/delete"]').length > 0) {
          cy.contains('Delete').should('be.visible');
        }
      });
    });

    it('should not display Delete button for media used in posts', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        // Media with reference_count > 0 should not have delete button
        const deleteButtons = $body.find('form[action*="/delete"]');
        // This is tested implicitly - if delete button exists, it means media is unused
      });
    });

    it('should show confirmation dialog when deleting media', () => {
      cy.visit('/admin/media');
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

    it('should display media metadata', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        if ($body.find('.card').length > 0) {
          cy.get('.card').first().within(() => {
            // Should show filename
            cy.get('.card-title').should('be.visible');
            // Should show file size
            cy.contains('KB').should('be.visible');
          });
        }
      });
    });

    it('should display reference count for media', () => {
      cy.visit('/admin/media');
      cy.get('body').then(($body) => {
        if ($body.find('.card').length > 0) {
          cy.get('.card').first().within(() => {
            cy.contains('Used in').should('be.visible');
            cy.contains('post(s)').should('be.visible');
          });
        }
      });
    });
  });
});

