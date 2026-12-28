Attribute VB_Name = "DemoMacro"
Option Explicit

' ---------------------------------------------------------------------------
' RANSOMWARE AWARENESS DEMONSTRATION - HARMLESS BY DESIGN
'
' This code changes only the cells and shapes of its own workbook. It contains
' no file access, network access, shell commands, registry access, or real
' encryption. "Client Files" is a typed list, not a folder on this computer.
' Original cell contents are kept on the hidden Backup sheet and copied back.
' ---------------------------------------------------------------------------

Private Const TABLE_AREA As String = "B8:H20"
Private Const FILE_AREA As String = "B6:E25"

Public DemoSpeed As Double      ' 0 or 1 = normal, 10 = ten times faster
Private isRunning As Boolean
Private isLocked As Boolean
Private secondsLeft As Long
Private nextTick As Date

Public Sub ReconcileGST()
    If isRunning Then Exit Sub
    ResetDemo   ' always start from clean data
    isRunning = True
    On Error GoTo Failed
    Randomize

    ' 1. A believable progress bar keeps the user waiting.
    Dim ws As Worksheet, i As Long, cell As Range
    Set ws = ThisWorkbook.Worksheets("Reconciliation")
    ws.Activate
    ShowProgress ws, True
    For i = 1 To 40
        SetProgress ws, i / 100, "Matching invoices with GSTR-2B..."
        Pause 0.06
    Next i

    ' 2. The figures turn into unreadable text.
    For Each cell In ws.Range(TABLE_AREA).Cells
        If Len(cell.Text) > 0 Then
            cell.NumberFormat = "@"
            cell.HorizontalAlignment = xlLeft
            cell.Value = Gibberish(IIf(cell.Column = 4, 8, 12))
            cell.Font.Color = RGB(190, 20, 35)
            i = i + 1
            If i Mod 3 = 0 Then SetProgress ws, 0.4 + 0.6 * (i - 41) / 84, "Calculating eligible ITC..."
            Pause 0.03
        End If
    Next cell
    Pause 0.5

    ' 3. The office files are "locked" one after another.
    Dim fs As Worksheet
    Set fs = ThisWorkbook.Worksheets("Client Files")
    fs.Visible = xlSheetVisible
    fs.Activate
    Pause 0.8
    For i = 1 To fs.Range(FILE_AREA).Rows.Count
        With fs.Range(FILE_AREA).Rows(i)
            .Cells(1, 1).Value = .Cells(1, 1).Value & ".locked"
            .Cells(1, 2).Value = "LOCKED File"
            .Cells(1, 4).Value = "Cannot open"
            .Font.Color = RGB(190, 20, 35)
            .Interior.Color = RGB(253, 236, 236)
        End With
        Pause 0.16
    Next i
    Pause 0.8

    ' 4. The ransom note takes over the screen.
    isLocked = True
    ShowProgress ws, False
    ShowNote
    isRunning = False
    Exit Sub
Failed:
    isRunning = False
    ResetDemo
    MsgBox "The demonstration stopped and was reset.", vbInformation, "Awareness demo"
End Sub

Private Sub ShowNote()
    Dim note As Worksheet
    Set note = ThisWorkbook.Worksheets("Ransom Note")
    note.Visible = xlSheetVisible
    note.Activate
    ShowWindowParts False
    Application.DisplayFullScreen = True
    FitToScreen note, "A1:P34"
    secondsLeft = 86399
    Tick
End Sub

Public Sub Tick()
    nextTick = 0
    If Not isLocked Then Exit Sub
    ThisWorkbook.Worksheets("Ransom Note").Shapes("Countdown").TextFrame2.TextRange.Text = _
        Format$(secondsLeft \ 3600, "00") & ":" & Format$((secondsLeft \ 60) Mod 60, "00") & ":" & _
        Format$(secondsLeft Mod 60, "00")
    If secondsLeft = 0 Then Exit Sub
    secondsLeft = secondsLeft - 1
    nextTick = Now + TimeSerial(0, 0, 1)
    Application.OnTime nextTick, "'" & ThisWorkbook.Name & "'!Tick"
End Sub

Private Sub StopClock()
    If nextTick = 0 Then Exit Sub
    On Error Resume Next
    Application.OnTime nextTick, "'" & ThisWorkbook.Name & "'!Tick", , False
    On Error GoTo 0
    nextTick = 0
End Sub

Public Sub RevealAttack()
    If isRunning Then Exit Sub
    StopClock
    LeaveFullScreen
    With ThisWorkbook.Worksheets("What Happened")
        .Visible = xlSheetVisible
        .Activate
        FitToScreen ThisWorkbook.Worksheets("What Happened"), "A1:F18"
    End With
End Sub

Public Sub RestoreFromBackup()
    If isRunning Then Exit Sub
    ResetDemo
    MsgBox "All sample data has been restored from the clean backup copy." & vbCrLf & vbCrLf & _
        "In a real attack this works only if the backup was offline and tested.", _
        vbInformation, "Restored"
End Sub

Public Sub ResetDemo()
    If isRunning Then Exit Sub
    isLocked = False
    StopClock
    LeaveFullScreen
    Dim saved As Worksheet
    Set saved = ThisWorkbook.Worksheets("Backup")
    CopyBack saved, "Reconciliation", TABLE_AREA, "B8"
    CopyBack saved, "Client Files", FILE_AREA, "B40"
    ShowProgress ThisWorkbook.Worksheets("Reconciliation"), False
    ThisWorkbook.Worksheets("Reconciliation").Activate
    ThisWorkbook.Worksheets("Ransom Note").Visible = xlSheetVeryHidden
    ThisWorkbook.Worksheets("What Happened").Visible = xlSheetVeryHidden
    ThisWorkbook.Worksheets("Reconciliation").Activate
End Sub

Public Sub CloseDown()
    isRunning = False
    ResetDemo
End Sub

' Excel will not close a workbook in full screen, and cannot leave full screen
' while closing. So the first close request is cancelled, and repeated just after.
Public Function MustCloseLater() As Boolean
    If Not (isRunning Or isLocked) Then Exit Function
    StopClock
    Application.OnTime Now, "'" & ThisWorkbook.Name & "'!FinishClosing"
    MustCloseLater = True
End Function

Public Function DemoActive() As Boolean
    DemoActive = isRunning Or isLocked
End Function

Public Sub FinishClosing()
    CloseDown
    ThisWorkbook.Saved = True
    ThisWorkbook.Close False
End Sub

Private Sub CopyBack(saved As Worksheet, target As String, area As String, origin As String)
    Dim destination As Range
    Set destination = ThisWorkbook.Worksheets(target).Range(area)
    saved.Range(origin).Resize(destination.Rows.Count, destination.Columns.Count).Copy destination
    Application.CutCopyMode = False
End Sub

Private Sub LeaveFullScreen()
    Application.DisplayFullScreen = False
    ShowWindowParts True
End Sub

Private Sub ShowWindowParts(visible As Boolean)
    With ThisWorkbook.Windows(1)
        .DisplayWorkbookTabs = visible
        .DisplayHorizontalScrollBar = visible
        .DisplayVerticalScrollBar = visible
    End With
End Sub

Private Sub FitToScreen(ws As Worksheet, area As String)
    ws.Range(area).Select
    ActiveWindow.Zoom = True
    ActiveWindow.ScrollRow = 1
    ActiveWindow.ScrollColumn = 1
    ws.Range("A1").Select
End Sub

Private Sub ShowProgress(ws As Worksheet, visible As Boolean)
    Dim item As Variant
    For Each item In Array("ProgressBox", "ProgressText", "ProgressTrack", "ProgressFill")
        ws.Shapes(item).Visible = visible
    Next item
End Sub

Private Sub SetProgress(ws As Worksheet, ByVal part As Double, message As String)
    If part > 1 Then part = 1
    ws.Shapes("ProgressFill").Width = Application.Max(1, ws.Shapes("ProgressTrack").Width * part)
    ws.Shapes("ProgressText").TextFrame2.TextRange.Text = message & "   " & Format$(part, "0%")
End Sub

Private Function Gibberish(length As Long) As String
    Const LETTERS As String = "ABCDEFGHKLMNPQRSTUVWXYZabcdefghkmnpqrstuvwxyz0123456789#$%&*?/"
    Dim i As Long
    For i = 1 To length
        Gibberish = Gibberish & Mid$(LETTERS, Int(Rnd * Len(LETTERS)) + 1, 1)
    Next i
End Function

Private Sub Pause(ByVal seconds As Double)
    If DemoSpeed > 0 Then seconds = seconds / DemoSpeed
    Dim start As Double
    start = Timer
    Do
        DoEvents
    Loop While Timer - start < seconds And Timer >= start
End Sub
