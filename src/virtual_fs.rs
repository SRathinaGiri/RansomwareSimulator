use serde::Serialize;

pub const FOLDERS: [&str; 6] = [
    "Accounts",
    "GST",
    "Income Tax",
    "Audit",
    "Payroll",
    "Clients",
];

#[derive(Clone, Serialize)]
pub struct Sample {
    pub name: &'static str,
    pub folder: &'static str,
    /// Size shown on screen. The in-memory text is much smaller.
    pub display_kb: u32,
    pub days_old: i64,
    text: String,
}

impl Sample {
    pub fn bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn extension(&self) -> &'static str {
        self.name.rsplit('.').next().unwrap_or_default()
    }
}

/// Folder index, file name, displayed size, and three fictional preview lines.
type Row = (usize, &'static str, u32, [&'static str; 3]);

#[rustfmt::skip]
const FILES: [Row; 36] = [
    (0, "Trial Balance FY 2025-26.xlsx", 842, ["Cash in hand            1,20,000 Dr", "Sundry Debtors         18,45,200 Dr", "Capital Account        19,65,200 Cr"]),
    (0, "Balance Sheet 31-03-2026.xlsx", 516, ["Total Assets           85,00,000", "Total Liabilities      32,00,000", "Net Worth              53,00,000"]),
    (0, "Profit and Loss FY 2025-26.xlsx", 488, ["Revenue              1,48,00,000", "Expenses             1,23,50,000", "Net Profit             24,50,000"]),
    (0, "Sales Register Dec 2026.xlsx", 3120, ["S-1041  Example Traders     2,95,000", "S-1042  Sample Textiles     1,18,000", "S-1043  Demo Foods            76,700"]),
    (0, "Purchase Register Dec 2026.xlsx", 2764, ["P-0871  Model Steels        4,13,000", "P-0872  Specimen Papers       35,400", "P-0873  Example Chemicals   1,77,000"]),
    (0, "Bank Statement Dec 2026.pdf", 1290, ["Opening balance         8,00,000", "Credits                12,40,000", "Closing balance        10,15,000"]),
    (1, "GSTR-1 Nov 2026.xlsx", 934, ["B2B taxable value      24,60,000", "CGST + SGST             4,42,800", "Status: Filed"]),
    (1, "GSTR-3B Nov 2026.pdf", 402, ["Output tax              4,42,800", "Eligible ITC            3,10,500", "Paid in cash            1,32,300"]),
    (1, "GSTR-2B Reconciliation.xlsx", 1876, ["Matched invoices             412", "Not in 2B                     17", "ITC at risk             1,06,920"]),
    (1, "GSTR-9 Working FY 2025-26.xlsx", 2210, ["Turnover per books   1,48,00,000", "Turnover per returns 1,47,20,000", "Difference                80,000"]),
    (1, "E-way Bill Register.xlsx", 768, ["EWB count                    238", "Expired                        3", "Cancelled                      5"]),
    (1, "Notice Reply Draft.docx", 96, ["Subject: Reply to ITC query", "Client: Example Traders", "Status: Partner review pending"]),
    (2, "ITR-6 Computation AY 2026-27.xlsx", 654, ["Book profit            24,50,000", "Disallowances           1,35,000", "Total income           25,85,000"]),
    (2, "Tax Audit 3CD Working.xlsx", 1442, ["Clause 21   reviewed", "Clause 34   TDS schedule pending", "Clause 44   GST expenditure split"]),
    (2, "Advance Tax Q3.xlsx", 118, ["Estimated tax           6,50,600", "Paid to date            2,92,770", "Payable by 15 Dec       1,95,180"]),
    (2, "TDS Return 26Q Q3.xlsx", 875, ["Deductees                     64", "TDS deducted            2,18,400", "Due date: 31 January"]),
    (2, "Form 26AS Client Copy.pdf", 311, ["TDS credits             1,84,200", "TCS credits                4,100", "Refund                       Nil"]),
    (2, "Assessment Order Copy.pdf", 1688, ["Fictional order", "Demand                  2,75,000", "Appeal window: 30 days"]),
    (3, "Audit Report Final Draft.docx", 284, ["Opinion: Unmodified", "Key audit matters: 2", "Status: Awaiting signature"]),
    (3, "Working Papers Debtors.xlsx", 1960, ["Confirmations sent            45", "Received                      38", "Alternative procedures         7"]),
    (3, "Working Papers Inventory.xlsx", 2445, ["Locations counted              3", "Variance                    1.2%", "NRV test: complete"]),
    (3, "Management Representation.docx", 74, ["Letter dated: draft", "Signed by: pending", "Annexures: 2"]),
    (3, "Bank Confirmation Scan.pdf", 5230, ["Confirmation received", "Balance agreed", "No liens reported"]),
    (3, "Audit Planning Memo.docx", 162, ["Materiality             7,40,000", "Performance mat.        5,55,000", "Risk areas: revenue, ITC"]),
    (4, "Payroll Dec 2026.xlsx", 698, ["EMP-001   Basic 48,000", "EMP-002   Basic 36,500", "EMP-003   Basic 41,250"]),
    (4, "PF ECR Dec 2026.xlsx", 142, ["Members                       25", "EPF wages               3,75,000", "Due date: 15 January"]),
    (4, "ESI Contribution.xlsx", 88, ["Insured persons               11", "Wages                   2,06,000", "Contribution               8,240"]),
    (4, "Form 16 Bundle.pdf", 7340, ["Certificates                  25", "Assessment year          2026-27", "Issued: yes"]),
    (4, "Employee Master.xlsx", 256, ["Active employees              25", "PAN verified                  25", "Bank details held             25"]),
    (4, "Leave Register.xlsx", 194, ["Opening leave                310", "Availed                      186", "Closing                      124"]),
    (5, "Client Master List.xlsx", 1108, ["Active clients               184", "Corporate                     61", "Individuals                  123"]),
    (5, "Portal Credentials.xlsx", 64, ["Never keep passwords in Excel!", "Use a password manager", "Enable MFA everywhere"]),
    (5, "DSC Register.xlsx", 132, ["Tokens in custody             47", "Expiring in 30 days            6", "Returned                       9"]),
    (5, "Engagement Letters 2026.pdf", 9210, ["Signed letters               171", "Pending                       13", "Period              FY 2026-27"]),
    (5, "Fee Outstanding Dec 2026.xlsx", 224, ["Billed                 38,20,000", "Collected              29,75,000", "Outstanding             8,45,000"]),
    (5, "Board Minutes Template.docx", 58, ["Meeting no. 04/2026-27", "Quorum: present", "Resolutions: 3"]),
];

pub fn samples() -> Vec<Sample> {
    FILES
        .iter()
        .enumerate()
        .map(|(index, (folder, name, display_kb, lines))| Sample {
            name,
            folder: FOLDERS[*folder],
            display_kb: *display_kb,
            days_old: (index as i64 * 5) % 23,
            text: format!(
                "A B C & Associates (fictional)\n{}\n\n{}",
                name.rsplit_once('.').map_or(*name, |(stem, _)| stem),
                lines.join("\n")
            ),
        })
        .collect()
}
