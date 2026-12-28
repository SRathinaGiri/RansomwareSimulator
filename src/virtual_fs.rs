use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Sample {
    pub name: &'static str,
    pub category: &'static str,
    text: &'static str,
}

impl Sample {
    pub fn bytes(&self) -> &'static [u8] {
        self.text.as_bytes()
    }
    pub fn text(&self) -> &'static str {
        self.text
    }
}

pub fn samples() -> Vec<Sample> {
    [
        (
            "TrialBalance.xlsx",
            "Accounting",
            "Fictional firm | Cash Dr 120000 | Capital Cr 120000",
        ),
        (
            "BalanceSheet.xlsx",
            "Financial statements",
            "Assets 850000 | Liabilities 320000 | Equity 530000",
        ),
        (
            "ProfitAndLoss.xlsx",
            "Financial statements",
            "Revenue 480000 | Expenses 355000 | Profit 125000",
        ),
        (
            "GST_Returns.xlsx",
            "GST",
            "Demo period April | Taxable value 100000 | Output GST 18000",
        ),
        (
            "IncomeTax_Return.pdf",
            "Income tax",
            "Example taxpayer DEMO-01 | Taxable income 720000",
        ),
        (
            "AuditReport.docx",
            "Audit",
            "Fictional engagement | Inventory sample reviewed | Draft only",
        ),
        (
            "Payroll.xlsx",
            "Payroll",
            "Demo employee EMP-01 | Basic 48000 | Allowances 12000",
        ),
        (
            "ClientMaster.xlsx",
            "Client information",
            "DEMO-C01 | Example Trading | Quarterly reporting",
        ),
        (
            "BankStatement.pdf",
            "Banking",
            "Demo bank ledger | Opening 80000 | Credit 20000 | Closing 100000",
        ),
        (
            "WorkingPapers.docx",
            "Audit documentation",
            "WP-01 | Debtors sampled | Follow-up scheduled",
        ),
        (
            "SalesRegister.xlsx",
            "Accounting",
            "Demo invoice S-01 | Sales 25000 | GST 4500",
        ),
        (
            "PurchaseRegister.xlsx",
            "Accounting",
            "Demo invoice P-01 | Purchases 12000 | GST 2160",
        ),
    ]
    .into_iter()
    .map(|(name, category, text)| Sample {
        name,
        category,
        text,
    })
    .collect()
}
