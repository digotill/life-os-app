"""Makes the statements in this folder. Every bank, name, number and sum in them is made up.
Run it only to change one: python3 tests/statements/make.py (needs reportlab, pypdf and Chromium)."""
import io, pathlib, subprocess, sys, tempfile
from pypdf import PdfReader, PdfWriter
from reportlab.lib.utils import ImageReader
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.pdfgen import canvas

HERE = pathlib.Path(__file__).parent
pdfmetrics.registerFont(TTFont("Body", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"))


def page(c, font, head, cols, rows, y=700, step=12):
    """`cols`: name, place, and "r" when it ends there. A row has one text for each of them."""
    c.setFont(font, 9)
    for i, t in enumerate(head):
        c.drawString(50, 790 - i * 13, t)
    for r in [[n for n, _, _ in cols]] + rows:
        for text, (_, x, end) in zip(r, cols):
            if text:
                (c.drawRightString if end else c.drawString)(x, y, text)
        y -= step


def coded(to):
    """A code before each payment, its words over two lines, the sum on the last of them, a balance for each day, two pages."""
    c = canvas.Canvas(to, pagesize=(595, 842), pageCompression=1, invariant=1)
    cols = [("Date", 50, 0), ("Payment type and details", 110, 0), ("Paid out", 400, 1), ("Paid in", 470, 1), ("Balance", 545, 1)]
    head = ["Harbour Bank", "Your Statement", "Ana Example   Account number 00012345", "4 November to 3 December 2026"]
    page(c, "Helvetica", head, cols, [
        ["", "BALANCE BROUGHT FORWARD", ".", "", "1,200.00"],
        ["04 Nov 26", "VIS  BASKETTO STORES 0001", "", "", ""], ["", "SAMPLETON", "38.20", "", ""],
        ["", "DD   PHONE CO", "22.00", "", "1,139.80"],
        ["06 Nov 26", "CR   ACME LTD PAYROLL", "", "1,450.00", ""], ["", ")))  TRAMLINE TRAVEL", "", "", ""], ["", "CHARGE", "2.80", "", ""],
        ["", ")))  TRAMLINE TRAVEL", "", "", ""], ["", "CHARGE", "2.80", "", "2,584.20"],
        ["", "BALANCE CARRIED FORWARD", "", "", "2,584.20"],
    ])
    c.showPage()
    page(c, "Helvetica", head, cols, [
        ["", "BALANCE BROUGHT FORWARD", ".", "", "2,584.20"],
        ["16 Nov 26", "BP   HOME LET LTD", "", "", ""], ["", "REF 12 @ 1.25", "1,650.00", "", "934.20"],
        ["01 Dec 26", "SO   NORTH FUND", "", "", ""], ["", "MONTHLY", "300.00", "", "634.20"],
        ["03 Dec 26", "CR   LAMP SHOP REFUND", "", "18.50", "652.70"],
        ["", "BALANCE CARRIED FORWARD", "", "", "652.70"],
        ["", "", "", "", ""], ["Credit interest 1.25 % AER, limit up to", "", "", "", "500.00"],
    ])
    c.save()


def plain(to):
    """Days without a year over the end of one, a font of its own, the sum on the first line, words under the table."""
    c = canvas.Canvas(to, pagesize=(595, 842), pageCompression=1, invariant=1)
    cols = [("Date", 50, 0), ("Description", 110, 0), ("Money out (£)", 400, 1), ("Money in (£)", 470, 1), ("Balance (£)", 545, 1)]
    page(c, "Body", ["Meadow Building Society", "Statement 20 December 2026 - 19 January 2027", "Rates change on 1 May 2027"], cols, [
        ["", "Opening balance", "", "", "£100.00"],
        ["21 Dec", "BASKETTO STORES", "£12.50", "", "£87.50"], ["", "Card ending 0001", "", "", ""],
        ["31 Dec", "12 MONKEYS CAFÉ", "£4.10", "", "£83.40"],
        ["2 Jan", "Ana Example", "", "£1,000.00", "£1,083.40"], ["", "21 MARKET STREET", "", "", ""],
        ["18 Jan", "GYMWHALE", "£29.00", "", "£1,054.40"],
        ["", "Closing balance", "", "", "£1,054.40"],
        ["", "", "", "", ""], ["Your deposits are safe up to a limit of", "", "", "", "£85,000.00"],
    ])
    c.save()


def saver(to):
    """A savings account, with its interest and the moves that the account of each day has too."""
    c = canvas.Canvas(to, pagesize=(595, 842), pageCompression=1, invariant=1)
    cols = [("Date", 50, 0), ("Details", 130, 0), ("Withdrawals", 400, 1), ("Deposits", 470, 1), ("Balance", 545, 1)]
    page(c, "Helvetica", ["Harbour Bank", "Regular Saver Statement", "Statement date 31 December 2026"], cols, [
        ["", "Balance brought forward", "", "", "5,000.00"],
        ["10/12/2026", "FROM ANA EXAMPLE", "", "400.00", "5,400.00"],
        ["31/12/2026", "GROSS INTEREST", "", "3.21", "5,403.21"],
        ["31/12/2026", "Closing balance", "", "", "5,403.21"],
    ])
    c.save()


def card(to):
    """A credit card: two days for each line, one column of sums, CR for what came back, and no balance."""
    c = canvas.Canvas(to, pagesize=(595, 842), pageCompression=0, invariant=1)
    cols = [("Transaction date", 50, 0), ("Posting date", 160, 0), ("Details", 250, 0), ("Amount", 545, 1)]
    page(c, "Courier", ["Pebble Card", "Statement date 12 Dec 2026"], cols, [
        ["28 Nov", "30 Nov", "FILMWORLD SAMPLETON", "11.00"], ["1 Dec", "2 Dec", "CLOTHBARN", "64.99"], ["5 Dec", "6 Dec", "CLOTHBARN", "64.99 CR"],
        ["", "", "Total", "11.00"],
    ])
    c.save()


def scan(to):
    from PIL import Image
    c = canvas.Canvas(to, pagesize=(595, 842), invariant=1)
    c.drawImage(ImageReader(Image.new("L", (60, 80), 220)), 0, 0, 595, 842)
    c.save()


def lock(source, to, how, password=""):
    w = PdfWriter(clone_from=PdfReader(source))
    w.encrypt(password, "the bank's own word", algorithm=how)
    w.write(to)


HTML = """<meta charset="utf-8"><style>body{font:13px "Liberation Sans"} td,th{padding:5px 14px 5px 0;text-align:left} .n{text-align:right}</style>
<h1>Pebble</h1><p>Ana Example, 01/12/2026 to 05/12/2026</p>
<table><tr><th>Date<th>Description<th class=n>Amount (GBP)<th class=n>Balance (GBP)
<tr><td>05/12/2026<td>SPOONDASH<br><small>Oakby</small><td class=n>\u22129.40<td class=n>1,075.60
<tr><td>03/12/2026<td>Office of fine figures<td class=n>\u22125.00<td class=n>1,085.00
<tr><td>01/12/2026<td>Bo Stores<td class=n>90.00<td class=n>1,090.00</table>"""


def browser(to):
    """As a browser prints it: the newest first, a minus for money out, letters as numbers of a font."""
    with tempfile.TemporaryDirectory() as d:
        (pathlib.Path(d) / "a.html").write_text(HTML, encoding="utf-8")
        subprocess.run([sys.argv[1] if len(sys.argv) > 1 else "google-chrome", "--headless", "--no-sandbox", "--disable-gpu", "--no-pdf-header-footer", f"--print-to-pdf={to}", f"{d}/a.html"], check=True, capture_output=True)


coded(str(HERE / "coded.pdf")); plain(str(HERE / "plain.pdf")); saver(str(HERE / "saver.pdf")); card(str(HERE / "card.pdf")); scan(str(HERE / "scan.pdf")); browser(str(HERE / "browser.pdf"))
for how in ["RC4-40", "RC4-128", "AES-128", "AES-256-R5", "AES-256"]:
    lock(HERE / "saver.pdf", HERE / f"locked-{how.lower()}.pdf", how)
lock(HERE / "saver.pdf", HERE / "password.pdf", "AES-256", "secret")
