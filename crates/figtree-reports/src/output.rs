//! Report output paths: the CSV behind E-mail/Excel and the PDF behind PDF.
//!
//! Both take the report's printed lines, so what is exported is exactly what the
//! window shows.
use std::fmt::Write as _;

/// A report as CSV: each printed line becomes one row, split where the text
/// carries a run of two or more spaces.
pub fn to_csv(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        let cells: Vec<&str> = line
            .split("  ")
            .map(str::trim)
            .filter(|cell| !cell.is_empty())
            .collect();
        for (index, cell) in cells.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            if cell.contains(',') || cell.contains('"') {
                out.push('"');
                out.push_str(&cell.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(cell);
            }
        }
        out.push('\n');
    }
    out
}

/// A report as a minimal PDF: one page per 62 printed lines, Courier 9 point,
/// portrait. No dependency, and the same text the window shows.
pub fn report_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    const PER_PAGE: usize = 62;
    let pages: Vec<&[String]> = if lines.is_empty() {
        vec![&[]]
    } else {
        lines.chunks(PER_PAGE).collect()
    };
    let mut objects: Vec<String> = Vec::new();
    // Object 1 is the catalogue, 2 the page tree, 3 the font; pages follow.
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_string());
    let page_ids: Vec<usize> = (0..pages.len()).map(|index| 4 + index * 2).collect();
    let kids: Vec<String> = page_ids.iter().map(|id| format!("{id} 0 R")).collect();
    objects.push(format!(
        "<< /Type /Pages /Count {} /Kids [{}] >>",
        pages.len(),
        kids.join(" ")
    ));
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>".to_string());
    for (index, page) in pages.iter().enumerate() {
        let content_id = page_ids[index] + 1;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
             /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>"
        ));
        let mut stream = String::from("BT\n/F1 9 Tf\n36 756 Td\n11 TL\n");
        for line in page.iter() {
            let escaped = line
                .replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)");
            let _ = writeln!(stream, "({escaped}) Tj\nT*");
        }
        stream.push_str("ET\n");
        objects.push(format!(
            "<< /Length {} >>\nstream\n{stream}endstream",
            stream.len()
        ));
    }
    let mut pdf = String::from("%PDF-1.4\n");
    let _ = writeln!(pdf, "% {}", title.replace(['(', ')'], ""));
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        let _ = writeln!(pdf, "{} 0 obj", index + 1);
        let _ = writeln!(pdf, "{object}");
        let _ = writeln!(pdf, "endobj");
    }
    let xref = pdf.len();
    let _ = writeln!(pdf, "xref");
    let _ = writeln!(pdf, "0 {}", objects.len() + 1);
    let _ = writeln!(pdf, "0000000000 65535 f ");
    for offset in offsets {
        let _ = writeln!(pdf, "{offset:010} 00000 n ");
    }
    let _ = writeln!(
        pdf,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        objects.len() + 1
    );
    pdf.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_keeps_a_line_per_row_and_joins_the_columns() {
        assert_eq!(
            to_csv(&[
                "Date        Amount".to_string(),
                "12/31/26    1,250.00".to_string()
            ]),
            "Date,Amount\n12/31/26,\"1,250.00\"\n"
        );
        assert_eq!(to_csv(&["a, b".to_string()]), "\"a, b\"\n");
    }

    #[test]
    fn the_pdf_has_a_catalogue_a_page_and_the_reference_text() {
        let pdf = report_pdf("Trial Balance", &["SYNTHETIC".to_string()]);
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4"), "{text}");
        assert!(text.contains("/Type /Catalog"), "{text}");
        assert!(text.contains("(SYNTHETIC) Tj"), "{text}");
        assert!(text.contains("startxref"), "{text}");
        assert!(text.ends_with("%%EOF\n"), "{text}");
    }

    #[test]
    fn long_reports_get_more_than_one_page() {
        let lines: Vec<String> = (0..130).map(|index| format!("line {index}")).collect();
        let pdf = String::from_utf8_lossy(&report_pdf("Long", &lines)).to_string();
        assert!(pdf.contains("/Count 3"), "{pdf}");
    }
}
