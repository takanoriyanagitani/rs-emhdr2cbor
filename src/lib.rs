use std::io;

use io::Read;

use io::BufWriter;
use io::Write;

use mailparse::MailHeader;

use minicbor::encode::Encoder;
use minicbor::encode::write::Writer;

pub fn hdr2cbor2wtr<W>(hdr: &MailHeader, enc: &mut Encoder<W>) -> Result<(), io::Error>
where
    W: minicbor::encode::write::Write,
{
    let key: &[u8] = hdr.get_key_raw();
    let val: &[u8] = hdr.get_value_raw();
    enc.bytes(key)
        .map_err(|_| "unable to encode the key")
        .map_err(io::Error::other)?;
    enc.bytes(val)
        .map_err(|_| "unable to encode the key")
        .map_err(io::Error::other)?;
    Ok(())
}

pub fn headers2writer<W>(hdrs: &[MailHeader], enc: &mut Encoder<W>) -> Result<(), io::Error>
where
    W: minicbor::encode::write::Write,
{
    for hdr in hdrs {
        hdr2cbor2wtr(hdr, enc)?;
    }
    Ok(())
}

pub fn mailhdr2wtr<W>(mailhdr: &[u8], enc: &mut Encoder<W>) -> Result<(), io::Error>
where
    W: minicbor::encode::write::Write,
{
    let pair = mailparse::parse_headers(mailhdr).map_err(io::Error::other)?;
    let (v, _) = pair;
    headers2writer(&v, enc)
}

pub fn rdr2mail2parsed2wtr<R, W>(r: R, w: W, buf: &mut Vec<u8>, limit: u64) -> Result<(), io::Error>
where
    R: Read,
    W: Write,
{
    let mut taken = r.take(limit);
    buf.clear();
    taken.read_to_end(buf)?;
    let cwtr = Writer::new(w);
    let mut enc = Encoder::new(cwtr);
    mailhdr2wtr(buf, &mut enc)?;
    let cwtr = enc.into_writer();
    let mut inner: W = cwtr.into_inner();
    inner.flush()
}

pub fn stdin2mail2parsed2stdout(buf: &mut Vec<u8>, limit: u64) -> Result<(), io::Error> {
    let o = io::stdout();
    let mut ol = o.lock();
    rdr2mail2parsed2wtr(io::stdin().lock(), BufWriter::new(&mut ol), buf, limit)?;
    ol.flush()
}
