//! The pages of a PDF as pictures, drawn by Windows itself from memory: no file, no other program, and no text to copy.

use super::R;
use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};

const NO: &str = "Windows cannot show this PDF. Save a copy to open it.";

fn load(bytes: &[u8]) -> windows::core::Result<PdfDocument> {
    let stream = InMemoryRandomAccessStream::new()?;
    let w = DataWriter::CreateDataWriter(&stream)?;
    w.WriteBytes(bytes)?;
    w.StoreAsync()?.join()?;
    w.FlushAsync()?.join()?;
    w.DetachStream()?;
    stream.Seek(0)?;
    PdfDocument::LoadFromStreamAsync(&stream)?.join()
}

fn draw(bytes: &[u8], n: u32, width: u32) -> windows::core::Result<Vec<u8>> {
    let page = load(bytes)?.GetPage(n)?;
    let how = PdfPageRenderOptions::new()?;
    how.SetDestinationWidth(width)?;
    let out = InMemoryRandomAccessStream::new()?;
    page.RenderWithOptionsToStreamAsync(&out, &how)?.join()?;
    let size = u32::try_from(out.Size()?).unwrap_or(0);
    let r = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
    r.LoadAsync(size)?.join()?;
    let mut png = vec![0u8; size as usize];
    r.ReadBytes(&mut png)?;
    Ok(png)
}

pub fn pages(bytes: &[u8]) -> R<u32> { load(bytes).and_then(|d| d.PageCount()).map_err(|_| NO.into()) }

/// Page `n`, from 0, as a PNG that is `width` pixels wide.
pub fn page(bytes: &[u8], n: u32, width: u32) -> R<Vec<u8>> { draw(bytes, n, width.clamp(200, 2400)).map_err(|_| NO.into()) }

#[cfg(test)]
mod tests {
    /// One empty page, 200 by 100 points. Windows wants the table of the places at its end.
    pub const ONE: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]>>endobj\nxref\n0 4\n0000000000 65535 f \n0000000009 00000 n \n0000000052 00000 n \n0000000101 00000 n \ntrailer<</Size 4/Root 1 0 R>>\nstartxref\n164\n%%EOF\n";

    #[test]
    #[ignore = "Wine has no PDF part: run it on Windows"]
    fn windows_draws_a_page() {
        assert_eq!(super::pages(ONE).unwrap(), 1);
        let png = super::page(ONE, 0, 400).unwrap();
        // Windows counts the width in points of the screen: at 175% the picture is 700 wide.
        let wide = u32::from_be_bytes(png[16..20].try_into().unwrap());
        assert!(png.starts_with(b"\x89PNG") && (400..=2000).contains(&wide), "{wide}");
        assert!(super::page(ONE, 1, 400).is_err() && super::pages(b"no pdf").is_err());
    }
}
