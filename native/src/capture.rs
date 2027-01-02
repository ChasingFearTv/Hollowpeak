//! Device-independent screenshot layout and PPM conversion. GPU readback rows
//! are padded to 256 bytes; padding must not appear in the saved image.
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout { pub width: u32, pub height: u32, pub pitch: u32, pub bytes: u64 }
impl Layout {
    pub fn new(width: u32, height: u32) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "invalid capture dimensions");
        if width == 0 || height == 0 { return Err(invalid()); }
        let pitch = width.checked_mul(4).and_then(|n| n.checked_add(255)).ok_or_else(invalid)? & !255;
        let bytes = u64::from(pitch) * u64::from(height);
        if usize::try_from(bytes).is_err() { return Err(invalid()); }
        Ok(Self { width, height, pitch, bytes })
    }
    pub fn ppm(self, pixels: &[u8], bgra: bool, mut output: impl Write) -> io::Result<()> {
        if pixels.len() as u64 != self.bytes {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "wrong capture buffer length"));
        }
        write!(output, "P6\n{} {}\n255\n", self.width, self.height)?;
        let mut row = Vec::with_capacity(self.width as usize * 3);
        for padded in pixels.chunks_exact(self.pitch as usize) {
            row.clear();
            for p in padded[..self.width as usize * 4].as_chunks::<4>().0 {
                if bgra { row.extend_from_slice(&[p[2],p[1],p[0]]); }
                else { row.extend_from_slice(&p[..3]); }
            }
            output.write_all(&row)?;
        }
        output.flush()
    }
}
#[test]
fn dimensions_and_padding() {
    let l=Layout::new(3,2).unwrap(); assert_eq!(l.pitch,256); assert_eq!(l.bytes,512);
    let mut pixels=vec![255;512]; pixels[..12].copy_from_slice(&[1,2,3,4,5,6,7,8,9,10,11,12]);
    pixels[256..268].copy_from_slice(&[13,14,15,16,17,18,19,20,21,22,23,24]);
    let mut rgb=Vec::new(); l.ppm(&pixels,false,&mut rgb).unwrap();
    assert_eq!(&rgb[..11],b"P6\n3 2\n255\n");
    assert_eq!(&rgb[11..],&[1,2,3,5,6,7,9,10,11,13,14,15,17,18,19,21,22,23]);
    rgb.clear(); l.ppm(&pixels,true,&mut rgb).unwrap();
    assert_eq!(&rgb[11..],&[3,2,1,7,6,5,11,10,9,15,14,13,19,18,17,23,22,21]);
    assert!(l.ppm(&pixels[..511],false,Vec::new()).is_err());
    assert!(Layout::new(0,1).is_err()); assert!(Layout::new(u32::MAX,1).is_err());
    assert_eq!(Layout::new(2560,1440).unwrap().pitch,10240);
}
