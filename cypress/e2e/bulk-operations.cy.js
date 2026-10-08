describe('Bulk Operations for Posts', () => {
  beforeEach(() => {
    cy.login();
  });

  describe('Bulk Actions Toolbar', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/manage');
    });

    it('should not display bulk actions toolbar initially', () => {
      cy.get('#bulk-actions-toolbar').should('not.be.visible');
    });

    it('should display bulk actions toolbar when posts are selected', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('#bulk-actions-toolbar').should('be.visible');
          cy.get('#selected-count').should('contain', '1 post selected');
        }
      });
    });

    it('should update selected count when multiple posts are selected', () => {
      cy.get('body').then(($body) => {
        const checkboxes = $body.find('.post-checkbox');
        if (checkboxes.length > 1) {
          cy.get('.post-checkbox').first().check();
          cy.get('.post-checkbox').eq(1).check();
          cy.get('#selected-count').should('contain', '2 posts selected');
        }
      });
    });

    it('should have Bulk Actions dropdown', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('#bulk-actions-toolbar').within(() => {
            cy.contains('Bulk Actions').should('be.visible');
            cy.get('button.dropdown-toggle').should('be.visible');
          });
        }
      });
    });

    it('should have Clear Selection button', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('#bulk-actions-toolbar').within(() => {
            cy.contains('Clear Selection').should('be.visible');
          });
        }
      });
    });

    it('should hide toolbar when selection is cleared', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('#bulk-actions-toolbar').should('be.visible');
          cy.contains('Clear Selection').click();
          cy.get('#bulk-actions-toolbar').should('not.be.visible');
        }
      });
    });
  });

  describe('Select All Functionality', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/manage');
    });

    it('should have Select All checkbox', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('#select-all-posts').should('be.visible');
        }
      });
    });

    it('should select all posts when Select All is checked', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('#select-all-posts').check();
          cy.get('.post-checkbox').each(($checkbox) => {
            cy.wrap($checkbox).should('be.checked');
          });
          cy.get('#bulk-actions-toolbar').should('be.visible');
        }
      });
    });

    it('should deselect all posts when Select All is unchecked', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('#select-all-posts').check();
          cy.get('#select-all-posts').uncheck();
          cy.get('.post-checkbox').each(($checkbox) => {
            cy.wrap($checkbox).should('not.be.checked');
          });
          cy.get('#bulk-actions-toolbar').should('not.be.visible');
        }
      });
    });

    it('should uncheck Select All when individual checkbox is unchecked', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('#select-all-posts').check();
          cy.get('.post-checkbox').first().uncheck();
          cy.get('#select-all-posts').should('not.be.checked');
        }
      });
    });
  });

  describe('Bulk Delete', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/manage');
    });

    it('should have Delete Selected option in dropdown', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Delete Selected').should('be.visible');
        }
      });
    });

    it('should show confirmation dialog when deleting selected posts', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.window().then((win) => {
            cy.stub(win, 'confirm').returns(false);
            cy.get('button.dropdown-toggle').click();
            cy.contains('Delete Selected').click();
            cy.window().its('confirm').should('have.been.called');
          });
        }
      });
    });
  });

  describe('Bulk Status Update', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/manage');
    });

    it('should have Change Status option in dropdown', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Change Status').should('be.visible');
        }
      });
    });

    it('should open bulk status modal when Change Status is clicked', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Change Status').click();
          cy.get('#bulkStatusModal').should('be.visible');
        }
      });
    });

    it('should display selected count in status modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Change Status').click();
          cy.get('#bulkStatusModal').within(() => {
            cy.get('#bulk-status-count').should('contain', '1');
            cy.contains('Change status for').should('be.visible');
          });
        }
      });
    });

    it('should have status dropdown in modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Change Status').click();
          cy.get('#bulkStatusModal').within(() => {
            cy.get('select[name="status"]').should('be.visible');
            cy.get('select[name="status"] option[value="draft"]').should('exist');
            cy.get('select[name="status"] option[value="scheduled"]').should('exist');
            cy.get('select[name="status"] option[value="published"]').should('exist');
          });
        }
      });
    });

    it('should have Cancel and Update Status buttons in modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Change Status').click();
          cy.get('#bulkStatusModal').within(() => {
            cy.contains('Cancel').should('be.visible');
            cy.contains('Update Status').should('be.visible');
          });
        }
      });
    });
  });

  describe('Bulk Schedule', () => {
    beforeEach(() => {
      cy.visit('/admin/posts/manage');
    });

    it('should have Schedule option in dropdown', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Schedule').should('be.visible');
        }
      });
    });

    it('should open bulk schedule modal when Schedule is clicked', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Schedule').click();
          cy.get('#bulkScheduleModal').should('be.visible');
        }
      });
    });

    it('should display selected count in schedule modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Schedule').click();
          cy.get('#bulkScheduleModal').within(() => {
            cy.get('#bulk-schedule-count').should('contain', '1');
            cy.contains('Schedule').should('be.visible');
          });
        }
      });
    });

    it('should have datetime input in schedule modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Schedule').click();
          cy.get('#bulkScheduleModal').within(() => {
            cy.get('input[name="schedule_time"]').should('be.visible');
            cy.get('input[name="schedule_time"]').should('have.attr', 'type', 'datetime-local');
            cy.get('input[name="schedule_time"]').should('have.attr', 'required');
          });
        }
      });
    });

    it('should have Cancel and Schedule buttons in modal', () => {
      cy.get('body').then(($body) => {
        if ($body.find('.post-checkbox').length > 0) {
          cy.get('.post-checkbox').first().check();
          cy.get('button.dropdown-toggle').click();
          cy.contains('Schedule').click();
          cy.get('#bulkScheduleModal').within(() => {
            cy.contains('Cancel').should('be.visible');
            cy.get('button[type="submit"]').should('be.visible').and('contain', 'Schedule');
          });
        }
      });
    });
  });
});

