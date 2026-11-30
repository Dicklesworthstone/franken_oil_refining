#!/usr/bin/env python3
"""Write the BD-010 fixture SitRep PDFs into this directory: minimal one-page PDFs (Helvetica text) whose first lines
copy the three issue-stamp layouts the real SitReps print (2024: "Situation Report #1 | <weekday, date> | <time zone>",
2017: "REPORT TIME & DATE: <time zone> | <weekday, date>", 2005: "<date> (<time zone>)") plus one date-only report.
Refuses to overwrite an existing file. Run: python3 tests/fixtures/bd_010/make_fixtures.py
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
PDFS = {
    "alpha_1.pdf": ["TLP:CLEAR", "Hurricane Alpha", "Situation Report #1 | Tuesday, July 9, 2024 | 11:00 AM CDT",
                    "EXECUTIVE SUMMARY", "Alpha made landfall near Matagorda, TX around 4:00 AM CDT, July 8, as a Category 1."],
    "alpha_2.pdf": ["Hurricane Alpha", "Situation Report #2", "Wednesday, July 10, 2024", "Two Gulf Coast refineries are restarting."],
    "beta_1.pdf": ["Tropical Storm Beta", "Situation Report #1 | Monday, September 21, 2020 | 5:00 PM CDT"],
    "old_1.pdf": ["Hurricane Old", "Situation Report #1 | Friday, October 2, 2020 | 9:00 AM EDT"],
    "harvey_13.pdf": ["Tropical Depression Harvey", "Event Report (Update #13)",
                      "REPORT TIME & DATE: 10:00 AM EDT | Friday, September 1, 2017", "INCIDENT START DATE: Friday, August 25, 2017"],
    "harvey_2.pdf": ["Hurricane Harvey", "Event Report (Update #2)", "REPORT TIME & DATE: 3:00 PM EDT | Saturday, August 26, 2017"],
    "katrina_092205_1500.pdf": ["OFFICE OF ELECTRICITY DELIVERY AND ENERGY RELIABILITY (OE)", "U.S. DEPARTMENT OF ENERGY",
                                "Hurricane Katrina Situation Report #41", "September 22, 2005 (3:00 PM EDT)"],
    "rita_092605_1100.pdf": ["Hurricane Rita Situation Report #9", "September 26, 2005 (11:00 AM EDT)"],
}


def pdf(lines):
    def esc(s):
        return s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
    body = "BT /F1 11 Tf 14 TL 72 740 Td " + " ".join(f"({esc(x)}) Tj T*" for x in lines) + " ET"
    objs = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
            f"<< /Length {len(body)} >>\nstream\n{body}\nendstream"]
    out, offs = b"%PDF-1.4\n", []
    for i, o in enumerate(objs, 1):
        offs.append(len(out))
        out += f"{i} 0 obj\n{o}\nendobj\n".encode("latin-1")
    xref = len(out)
    out += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode()
    out += b"".join(f"{o:010d} 00000 n \n".encode() for o in offs)
    out += f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
    return out


if __name__ == "__main__":
    for name, lines in PDFS.items():
        with open(os.path.join(HERE, name), "xb") as fh:
            fh.write(pdf(lines))
    print(sorted(PDFS))
