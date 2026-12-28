"""Builds GST_Reconciliation_Demo.xlsm with a private Excel instance.

Needs Windows, desktop Excel and pywin32, plus Excel's "Trust access to the VBA
project object model" option while building. Usage: python build_workbook.py
"""
from pathlib import Path
import win32com.client as win32

HERE = Path(__file__).resolve().parent
OUT = HERE / "GST_Reconciliation_Demo.xlsm"
FONT = "Segoe UI"
VERY_HIDDEN, CENTER, LEFT, RIGHT = 2, -4108, -4131, -4152


def rgb(r, g, b):
    return r + g * 256 + b * 65536


NAVY, ORANGE, WHITE = rgb(22, 66, 110), rgb(237, 119, 18), rgb(255, 255, 255)
RED, DARK, GREEN, GREY = rgb(122, 8, 20), rgb(78, 2, 10), rgb(16, 112, 62), rgb(110, 110, 110)
LOSS = rgb(196, 30, 42)

INVOICES = [
    ("33ABCDE1234F1Z5", "Example Traders", "ET/1041", 53100, 53100),
    ("29ABCDE1234F1Z5", "Sample Textiles Pvt Ltd", "ST/0212", 88200, 0),
    ("27ABCDE1234F1Z5", "Model Steels", "MS/7751", 74340, 74340),
    ("33FGHIJ5678K1Z9", "Specimen Papers", "SP/0093", 6372, 6372),
    ("07ABCDE1234F1Z5", "Example Chemicals", "EC/4410", 131860, 0),
    ("33LMNOP9012Q1Z3", "Demo Foods LLP", "DF/0388", 13806, 13806),
    ("24ABCDE1234F1Z5", "Pattern Plastics", "PP/1207", 96240, 0),
    ("36ABCDE1234F1Z5", "Placeholder Motors", "PM/0066", 45900, 45900),
    ("33RSTUV3456W1Z1", "Illustration Prints", "IP/0519", 9720, 9720),
    ("32ABCDE1234F1Z5", "Mock Spices", "MK/2204", 78016, 0),
    ("19ABCDE1234F1Z5", "Dummy Jute Works", "DJ/0831", 88000, 0),
    ("33WXYZA7890B1Z7", "Notional Packaging", "NP/1190", 27540, 27540),
]
FILES = [
    ("Trial Balance FY 2025-26.xlsx", 842), ("Balance Sheet 31-03-2026.xlsx", 516),
    ("Sales Register Dec 2026.xlsx", 3120), ("Purchase Register Dec 2026.xlsx", 2764),
    ("Bank Statement Dec 2026.pdf", 1290), ("GSTR-1 Nov 2026.xlsx", 934),
    ("GSTR-3B Nov 2026.pdf", 402), ("GSTR-9 Working FY 2025-26.xlsx", 2210),
    ("ITR-6 Computation AY 2026-27.xlsx", 654), ("Tax Audit 3CD Working.xlsx", 1442),
    ("TDS Return 26Q Q3.xlsx", 875), ("Audit Report Final Draft.docx", 284),
    ("Working Papers Debtors.xlsx", 1960), ("Bank Confirmation Scan.pdf", 5230),
    ("Payroll Dec 2026.xlsx", 698), ("Form 16 Bundle.pdf", 7340),
    ("Client Master List.xlsx", 1108), ("DSC Register.xlsx", 132),
    ("Engagement Letters 2026.pdf", 9210), ("Fee Outstanding Dec 2026.xlsx", 224),
]
KINDS = {"xlsx": "Excel Worksheet", "docx": "Word Document", "pdf": "PDF Document"}
STORY = [
    ("1. Opened the mail attachment", "A GST utility from a “Compliance Cell”",
     "Carries code inside an ordinary looking .xlsm file", "Verify the sender. Filter macro attachments."),
    ("2. Clicked “Enable Content”", "The yellow bar went away",
     "The attacker’s code gets permission to run", "Block macros by policy. Allow only signed ones."),
    ("3. Clicked the GST button", "A normal progress bar",
     "Runs with your access rights and brings in the main malware", "Endpoint protection. No admin rights for daily work."),
    ("4. Waited for the result", "“Calculating eligible ITC…”",
     "Copies client data, looks for backups and shared folders", "Separate the network. Alert on unusual file activity."),
    ("5. Figures became unreadable", "Files renamed to .locked",
     "Encrypts every file you are able to edit", "Least-privilege access to client folders."),
    ("6. The ransom note appeared", "₹5,00,000 and a countdown",
     "Paying does not guarantee recovery or secrecy", "Offline, tested backup. Incident response plan."),
]


def box(ws, name, area, text, size, ink=WHITE, fill=None, bold=False, align=1, macro=None, shape=1):
    left, top, width, height = area
    s = ws.Shapes.AddShape(shape, left, top, width, height)
    s.Name = name
    s.Placement = 3
    s.Line.Visible = False
    if fill is None:
        s.Fill.Visible = False
    else:
        s.Fill.ForeColor.RGB = fill
    frame = s.TextFrame2
    frame.WordWrap = True
    frame.VerticalAnchor = 3
    r = frame.TextRange
    r.Text = text
    r.Font.Name, r.Font.Size, r.Font.Bold = FONT, size, bold
    r.Font.Fill.ForeColor.RGB = ink
    r.ParagraphFormat.Alignment = align
    if macro:
        s.OnAction = macro
    return s


def reconciliation(ws):
    for column, width in zip("ABCDEFGH", (2, 21, 27, 13, 21, 19, 18, 19)):
        ws.Columns(column).ColumnWidth = width
    ws.Range("A1:H5").Interior.Color = NAVY
    ws.Rows("1:5").RowHeight = 19
    ws.Range("B2").Value = "GST Reconciliation Utility"
    ws.Range("B2").Font.Size = 22
    ws.Rows(2).RowHeight = 32
    ws.Range("B3").Value = "GSTR-2B vs Purchase Register  |  December 2026"
    ws.Range("B2:B3").Font.Color = WHITE
    ws.Range("B2").Font.Bold = True
    ws.Range("B7:H7").Value = ("Supplier GSTIN", "Supplier", "Invoice No.", "ITC as per books (₹)",
                               "ITC as per 2B (₹)", "Difference (₹)", "Status")
    ws.Range("B7:H7").Interior.Color = rgb(216, 228, 240)
    ws.Range("B7:H7").Font.Bold = True
    for i, (gstin, name, invoice, books, portal) in enumerate(INVOICES, 8):
        ws.Range(f"B{i}:F{i}").Value = (gstin, name, invoice, books, portal)
        ws.Range(f"G{i}").Formula = f"=E{i}-F{i}"
        ws.Range(f"H{i}").Formula = f'=IF(G{i}=0,"Matched","Not in GSTR-2B")'
        ws.Range(f"H{i}").Font.Color = GREEN if books == portal else LOSS
    ws.Range("C20").Value = "Total ITC mismatch"
    ws.Range("G20").Formula = "=SUM(G8:G19)"
    ws.Range("B20:H20").Font.Bold = True
    ws.Range("G20").Font.Color = LOSS
    ws.Range("E8:G20").NumberFormat = "[>=10000000]##\\,##\\,##\\,##0;[>=100000]##\\,##\\,##0;##,##0"
    ws.Range("E7:G7").HorizontalAlignment = RIGHT
    ws.Range("H7:H20").IndentLevel = 1
    ws.Range("B7:H20").Borders.Color = rgb(205, 210, 216)
    ws.Rows("7:20").RowHeight = 21
    ws.Range("B22").Value = "Awareness demonstration workbook. All names, GSTINs and figures are fictional."
    ws.Range("B22").Font.Color = GREY
    right = ws.Range("I1").Left
    box(ws, "ReconcileButton", (right - 330, 24, 310, 52), "Click me for GST Reconciliation", 16,
        fill=ORANGE, bold=True, align=2, macro="ReconcileGST", shape=5)
    x, y = 250, 215
    panel = box(ws, "ProgressBox", (x, y, 430, 105), "", 11, fill=WHITE, shape=5)
    panel.Line.Visible = True
    panel.Line.ForeColor.RGB = rgb(120, 130, 140)
    panel.Shadow.Visible = True
    panel.Adjustments.SetItem(1, 0.05)
    box(ws, "ProgressText", (x + 12, y + 16, 406, 30), "", 13, ink=rgb(40, 40, 40))
    box(ws, "ProgressTrack", (x + 20, y + 60, 390, 14), "", 8, fill=rgb(222, 222, 222))
    box(ws, "ProgressFill", (x + 20, y + 60, 1, 14), "", 8, fill=GREEN)
    for name in ("ProgressBox", "ProgressText", "ProgressTrack", "ProgressFill"):
        ws.Shapes(name).Visible = False


def client_files(ws):
    for column, width in zip("ABCDE", (2, 48, 22, 14, 18)):
        ws.Columns(column).ColumnWidth = width
    ws.Range("B2").Value = "Client Data"
    ws.Range("B2").Font.Size = 20
    ws.Range("B2").Font.Bold = True
    ws.Range("B3").Value = "This PC  ›  Office Server (Z:)  ›  Client Data     (sample list, not real files)"
    ws.Range("B3").Font.Color = GREY
    ws.Range("B5:E5").Value = ("Name", "Type", "Size", "Status")
    ws.Range("B5:E5").Font.Bold = True
    ws.Range("B5:E5").Interior.Color = rgb(232, 238, 246)
    for i, (name, size) in enumerate(FILES, 6):
        ws.Range(f"B{i}:E{i}").Value = (name, KINDS[name.rsplit(".", 1)[1]], size, "Available")
    ws.Range("D6:D25").NumberFormat = '#,##0" KB"'
    ws.Range("B5:E25").Borders(12).Color = rgb(228, 228, 228)
    ws.Range("D5").HorizontalAlignment = RIGHT
    ws.Range("E5:E25").IndentLevel = 1
    ws.Rows("5:25").RowHeight = 19.5


def ransom_note(ws):
    ws.Cells.Interior.Color = RED
    ws.Columns("A:P").ColumnWidth = 11.8
    ws.Rows("1:34").RowHeight = 17
    width = ws.Range("Q1").Left
    left, x = 24, 250
    wide = width - x - 24
    box(ws, "Lock", (left, 20, 200, 110), "\U0001F512", 66, align=2)
    box(ws, "Title", (x, 22, wide, 56), "Oops! Your files have been encrypted.", 30, bold=True)
    for i, (name, label, value) in enumerate((
        ("Countdown", "Price doubles in", "23:59:59"),
        ("FileCount", "Files encrypted", str(len(FILES))),
        ("Amount", "Amount demanded", "₹5,00,000"),
    )):
        y = 150 + 112 * i
        box(ws, name + "Card", (left, y, 200, 98), "", 10, fill=DARK, shape=5)
        box(ws, name + "Label", (left, y + 8, 200, 24), label, 12, ink=rgb(255, 205, 205), align=2)
        box(ws, name, (left, y + 34, 200, 50), value, 27, ink=rgb(255, 224, 92), bold=True, align=2)
    sections = [
        ("What happened to my computer?", "Your accounts, GST and income tax records, audit working papers, payroll and client documents are locked. You cannot open them without our key."),
        ("We also have a copy", "Client PAN, bank details and financial statements were copied. If you do not pay, they will be published and your clients will be informed."),
        ("Can I recover my files?", "Only we hold the key. Do not call a technician. Any attempt to repair will destroy your data permanently."),
        ("How do I pay?", "Payment address:  [ withheld: this is a simulation ]"),
    ]
    note = box(ws, "Note", (x, 90, wide, 392), "\r\r".join(f"{a}\r{b}" for a, b in sections), 14,
               ink=rgb(32, 32, 32), fill=WHITE)
    note.TextFrame2.MarginLeft = note.TextFrame2.MarginRight = 20
    start = 1
    for heading, detail in sections:
        font = note.TextFrame.Characters(start, len(heading)).Font
        font.Size, font.Bold, font.Color = 17, True, LOSS
        start += len(heading) + len(detail) + 3
        if start < len(note.TextFrame2.TextRange.Text):
            note.TextFrame.Characters(start - 1, 1).Font.Size = 7
    box(ws, "Disclaimer", (left, 500, 330, 40), "Awareness simulation. No real files are affected.", 11,
        ink=rgb(255, 205, 205))
    box(ws, "RevealButton", (width - 24 - 410, 500, 200, 40), "What really happened?", 13, fill=DARK,
        bold=True, align=2, macro="RevealAttack", shape=5)
    box(ws, "RestoreButton", (width - 24 - 200, 500, 200, 40), "Restore from backup", 13, fill=GREEN,
        bold=True, align=2, macro="RestoreFromBackup", shape=5)


def what_happened(ws):
    for column, width in zip("ABCDEF", (2, 42, 44, 62, 60, 2)):
        ws.Columns(column).ColumnWidth = width
    ws.Range("B2").Value = "One click on a GST button. What really happened?"
    ws.Range("B2").Font.Size = 22
    ws.Range("B2").Font.Bold = True
    ws.Range("B4:E4").Value = ("What the user did", "What the user saw", "What a real attack does", "What would have stopped it")
    ws.Range("B4:E4").Font.Bold = True
    ws.Range("B4:E4").Font.Color = WHITE
    ws.Range("B4:E4").Interior.Color = NAVY
    ws.Rows(4).RowHeight = 28
    for i, row in enumerate(STORY, 5):
        ws.Range(f"B{i}:E{i}").Value = row
    body = ws.Range("B5:E10")
    body.WrapText = True
    body.Font.Size = 13
    body.RowHeight = 50
    body.Borders.Color = rgb(205, 210, 216)
    ws.Range("B4:E10").VerticalAlignment = CENTER
    ws.Range("B5:B10").Font.Bold = True
    ws.Range("D5:D10").Font.Color = LOSS
    ws.Range("E5:E10").Font.Color = GREEN
    ws.Range("B12").Value = "This demo changed only its own sheets. It has no code that touches files, the network or Windows. Press Alt+F11 to read it."
    ws.Range("B12").Font.Color = GREY
    top = ws.Range("B14").Top
    box(ws, "RestoreButton2", (ws.Range("B14").Left, top, 220, 42), "Restore from backup", 14, fill=GREEN,
        bold=True, align=2, macro="RestoreFromBackup", shape=5)


def build():
    excel = win32.DispatchEx("Excel.Application")
    try:
        excel.Visible = False
        excel.DisplayAlerts = False
        wb = excel.Workbooks.Add(-4167)
        makers = [("Reconciliation", reconciliation), ("Client Files", client_files),
                  ("Ransom Note", ransom_note), ("What Happened", what_happened)]
        # Add the code first, so button macros resolve to this workbook.
        source = (HERE / "DemoMacro.bas").read_text(encoding="ascii").split("\n", 1)[1]
        module = wb.VBProject.VBComponents.Add(1)
        module.Name = "DemoMacro"
        if module.CodeModule.CountOfLines:  # an automatic "Option Explicit"
            module.CodeModule.DeleteLines(1, module.CodeModule.CountOfLines)
        module.CodeModule.AddFromString(source.replace("\n", "\r\n"))
        # Add() puts each new sheet before the active one, so create in reverse.
        wb.Worksheets(1).Name = "Backup"
        for name, _ in reversed(makers):
            wb.Worksheets.Add().Name = name
        for name, maker in makers:
            ws = wb.Worksheets(name)
            ws.Cells.Font.Name = FONT
            ws.Cells.Font.Size = 11
            ws.Activate()
            excel.ActiveWindow.DisplayGridlines = False
            excel.ActiveWindow.DisplayHeadings = name == "Reconciliation"
            maker(ws)
        saved = wb.Worksheets("Backup")
        # Same addresses as the original table, so its formulas stay correct.
        wb.Worksheets("Reconciliation").Range("B8:H20").Copy(saved.Range("B8"))
        wb.Worksheets("Client Files").Range("B6:E25").Copy(saved.Range("B40"))
        for name in ("Ransom Note", "What Happened", "Backup"):
            wb.Worksheets(name).Visible = VERY_HIDDEN
        code = wb.VBProject.VBComponents(wb.CodeName or "ThisWorkbook").CodeModule
        code.AddFromString(
            "Private Sub Workbook_BeforeSave(ByVal SaveAsUI As Boolean, Cancel As Boolean)\r\n"
            "    If DemoActive() Then Cancel = True   ' never save the locked state\r\nEnd Sub\r\n\r\n"
            "Private Sub Workbook_BeforeClose(Cancel As Boolean)\r\n"
            "    If MustCloseLater() Then Cancel = True Else Me.Saved = True\r\nEnd Sub\r\n")
        wb.BuiltinDocumentProperties("Title").Value = "Ransomware awareness demonstration (harmless)"
        wb.BuiltinDocumentProperties("Author").Value = "Awareness seminar"
        wb.Worksheets("Reconciliation").Activate()
        wb.Worksheets("Reconciliation").Range("A1").Select()
        OUT.unlink(missing_ok=True)
        wb.SaveAs(str(OUT), 52)
        wb.Close(False)
        print("built", OUT)
    finally:
        excel.Quit()


if __name__ == "__main__":
    build()
