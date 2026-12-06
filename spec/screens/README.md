# spec/screens

Facts extracted from screen captures of the reference application running a
synthetic test company. These JSON files are the build input for the window
layout; they hold geometry, labels, control types, defaults and enabled state
only.

The captures themselves live **outside this repo** at
`~/projects/peachtree-vm/captures/` and are **never committed** (see
`.gitignore`: no `*.png`, no captures directory). No vendor bitmap, icon, help
text or prose is reproduced here; vendor trademarks are replaced by `Figtree`
and the observed raw text is not stored at all (a label that had to be
rebranded carries `label_rebranded` and no `label_observed`).

Coordinates are screen pixels read off the 1024x768 captures, accurate to a few
pixels; windows are placed by their outer frame, fields by their visual rect.

| slug | capture | kind | fields |
| --- | --- | --- | --- |
| accounts-list | p-17-chart-of-accounts.png | list | 22 |
| account-reconciliation | p-24-account-reconciliation.png | list | 23 |
| action-items | p-34-action-items.png | list | 8 |
| change-accounting-period | p-58-change-accounting-period.png | dialog | 7 |
| company-home | p-15-company-home.png | nav | 68 |
| customers-list | p-01-customers-list.png | list | 25 |
| employees-payroll-home | p-02-employees-payroll-home.png | nav | 42 |
| general-journal-entry | p-54-general-journal-entry-clean.png | dialog | 11 |
| general-journal-list | p-16-general-journal-list.png | list | 22 |
| inventory-adjustments | p-45-inventory-adjustments.png | dialog | 13 |
| maintain-chart-of-accounts | p-22-maintain-chart-of-accounts.png | dialog | 9 |
| maintain-company-information | p-52-maintain-company-information.png | dialog | 19 |
| maintain-customers-general | p-03-maintain-customer-general.png | dialog | 31 |
| maintain-customers-payment-credit | p-08-maintain-customer-paymentcredit.png | dialog | 22 |
| maintain-employees-general | p-40-maintain-employee-general.png | dialog | 29 |
| maintain-inventory-items-general | p-14-maintain-item.png | dialog | 29 |
| maintain-vendors-general | p-10-maintain-vendor-general.png | dialog | 24 |
| menu-maintain | p-20-maintain-menu.png | nav | 16 |
| menu-reports-forms | p-55-reports-and-forms-menu.png | nav | 17 |
| menu-tasks | p-18-tasks-menu.png | nav | 29 |
| payroll-setup-wizard | p-35-payroll-setup-wizard.png | wizard | 7 |
| purchase-orders-entry | p-63-purchase-order-entry.png | dialog | 23 |
| purchases-receive-inventory | p-33-purchases-receive-inventory.png | dialog | 19 |
| report-balance-sheet | p-91-balance-sheet-output.png | report | 20 |
| report-income-statement | p-90-income-statement-output.png | report | 13 |
| select-cash-account | p-30-receipts-select-cash-account.png | dialog | 2 |
| select-for-deposit | p-31-select-for-deposit.png | list | 14 |
| select-report-or-form-invoices | p-93-forms-tab-invoices.png | list | 7 |
| select-report-or-form-letters | p-49-select-report-forms-tab.png | list | 8 |
| select-report-or-form-reports | p-47-select-report-or-form-clean.png | list | 5 |
| set-up-sales-taxes | p-74-sales-tax-wizard.png | wizard | 7 |
| time-tickets | p-42-time-tickets.png | dialog | 32 |
| year-end-wizard-welcome | p-60-year-end-wizard-welcome.png | wizard | 9 |
