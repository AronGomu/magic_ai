//! Offline search. An Oracle entry describes a card. It grants no play rights.
use flate2::read::GzDecoder;
use mtg_cards::{Card, Catalog};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    io::{self, Read},
    sync::{
        Arc, OnceLock,
        mpsc::{self, Receiver},
    },
};

const MAGIC: &[u8; 4] = b"MCX1";
const FORMAT_VERSION: u32 = 1;
const HEADER_LEN: usize = 64;
const CARD_RECORD_LEN: usize = 44;
const FACE_RECORD_LEN: usize = 16;
const COLOR_SET_RECORD_LEN: usize = 8;
const COLOR_ITEM_RECORD_LEN: usize = 4;
const BY_NAME_RECORD_LEN: usize = 8;
const NAME_RECORD_LEN: usize = 4;
const PREFIX_RECORD_LEN: usize = 4;
const TRIGRAM_RECORD_LEN: usize = 12;
const NONE_ID: u32 = u32::MAX;
const FLAG_HAS_CMC: u16 = 1 << 0;
const PREFIX_BLOCK_SIZE: usize = 64;
const MAX_PREALLOC_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Face {
    pub name: String,
    pub type_line: Option<String>,
    pub mana_cost: Option<String>,
    pub oracle_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CardInfo {
    pub oracle_id: String,
    pub layout: String,
    pub name: String,
    pub type_line: Option<String>,
    pub mana_cost: Option<String>,
    pub oracle_text: Option<String>,
    pub rarity: Option<String>,
    pub colors: Option<Vec<String>>,
    pub cmc: Option<f32>,
    #[serde(default)]
    pub card_faces: Vec<Face>,
}

enum IndexData {
    Binary(Box<BinaryIndex>),
    Fallback(FallbackIndex),
}

struct FallbackIndex {
    names: Vec<(String, String)>,
}

struct BinaryIndex {
    buf: Vec<u8>,
    card_count: usize,
    face_count: usize,
    color_set_count: usize,
    color_item_count: usize,
    by_name_count: usize,
    name_count: usize,
    trigram_count: usize,
    string_count: usize,
    cards_off: usize,
    faces_off: usize,
    color_sets_off: usize,
    color_items_off: usize,
    by_name_off: usize,
    names_off: usize,
    prefix_order_off: usize,
    trigrams_off: usize,
    postings_off: usize,
    postings_len: usize,
    string_offsets_off: usize,
    strings_off: usize,
    folded_str: String,
    folded_offsets: Vec<u32>,
    prefix_block_min: Vec<u32>,
    materialized: Box<[OnceLock<Box<CardInfo>>]>,
}

#[derive(Clone, Copy)]
struct TrigramEntry {
    postings_off: usize,
    postings_end: usize,
    count: u32,
}

struct PostingIter<'a> {
    data: &'a [u8],
    pos: usize,
    prev: Option<u32>,
    limit: usize,
}

impl<'a> PostingIter<'a> {
    fn new(data: &'a [u8], limit: usize) -> Self {
        Self {
            data,
            pos: 0,
            prev: None,
            limit,
        }
    }
}

impl Iterator for PostingIter<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.pos >= self.data.len() {
            return None;
        }
        let mut delta = 0u32;
        let mut shift = 0u32;
        loop {
            let b = *self.data.get(self.pos)?;
            self.pos += 1;
            if shift >= 32 {
                return None;
            }
            delta |= u32::from(b & 0x7F).checked_shl(shift)?;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
        }
        let idx = match self.prev {
            None => delta,
            Some(prev) => prev.checked_add(1)?.checked_add(delta)?,
        };
        if (idx as usize) >= self.limit {
            return None;
        }
        self.prev = Some(idx);
        Some(idx)
    }
}

#[inline]
fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(buf[off..off + 4].try_into().unwrap())
}

#[inline]
fn read_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes(buf[off..off + 2].try_into().unwrap())
}

fn section_span(
    offset: usize,
    count: usize,
    elem_size: usize,
    total_len: usize,
) -> Result<(usize, usize), String> {
    let bytes = count
        .checked_mul(elem_size)
        .ok_or_else(|| "card index section size overflow".to_owned())?;
    let end = offset
        .checked_add(bytes)
        .ok_or_else(|| "card index section offset overflow".to_owned())?;
    if end > total_len {
        return Err("card index truncated".to_owned());
    }
    Ok((offset, end))
}

impl BinaryIndex {
    fn parse(buf: Vec<u8>) -> Result<Self, String> {
        if buf.len() < HEADER_LEN {
            return Err("card index header truncated".to_owned());
        }
        if &buf[0..4] != MAGIC {
            return Err("invalid card index magic".to_owned());
        }
        let version = read_u32(&buf, 4);
        if version != FORMAT_VERSION {
            return Err(format!("unsupported card index version {version}"));
        }
        let card_count = read_u32(&buf, 8) as usize;
        let face_count = read_u32(&buf, 12) as usize;
        let color_set_count = read_u32(&buf, 16) as usize;
        let color_item_count = read_u32(&buf, 20) as usize;
        let by_name_count = read_u32(&buf, 24) as usize;
        let name_count = read_u32(&buf, 28) as usize;
        let trigram_count = read_u32(&buf, 32) as usize;
        let postings_len = read_u32(&buf, 36) as usize;
        let string_count = read_u32(&buf, 40) as usize;
        let strings_len = read_u32(&buf, 44) as usize;
        for word in 0..4 {
            if read_u32(&buf, 48 + word * 4) != 0 {
                return Err("nonzero reserved card index header field".to_owned());
            }
        }

        let total_len = buf.len();
        let (cards_off, off) = section_span(HEADER_LEN, card_count, CARD_RECORD_LEN, total_len)?;
        let (faces_off, off) = section_span(off, face_count, FACE_RECORD_LEN, total_len)?;
        let (color_sets_off, off) =
            section_span(off, color_set_count, COLOR_SET_RECORD_LEN, total_len)?;
        let (color_items_off, off) =
            section_span(off, color_item_count, COLOR_ITEM_RECORD_LEN, total_len)?;
        let (by_name_off, off) = section_span(off, by_name_count, BY_NAME_RECORD_LEN, total_len)?;
        let (names_off, off) = section_span(off, name_count, NAME_RECORD_LEN, total_len)?;
        let (prefix_order_off, off) = section_span(off, name_count, PREFIX_RECORD_LEN, total_len)?;
        let (trigrams_off, off) = section_span(off, trigram_count, TRIGRAM_RECORD_LEN, total_len)?;
        let (postings_off, off) = section_span(off, postings_len, 1, total_len)?;
        let string_offset_entries = string_count
            .checked_add(1)
            .ok_or_else(|| "string table count overflow".to_owned())?;
        let (string_offsets_off, off) = section_span(off, string_offset_entries, 4, total_len)?;
        let (strings_off, off) = section_span(off, strings_len, 1, total_len)?;
        if off != total_len {
            return Err("unexpected trailing bytes in card index".to_owned());
        }

        // Validate UTF-8 once over the entire contiguous string arena.
        let strings_str = std::str::from_utf8(&buf[strings_off..strings_off + strings_len])
            .map_err(|_| "invalid UTF-8 in card index string arena".to_owned())?;

        // Validate string_offsets monotonicity and UTF-8 char boundaries.
        let first_off = read_u32(&buf, string_offsets_off) as usize;
        if first_off != 0 {
            return Err("string offset table must start at 0".to_owned());
        }
        let mut prev_str_off = 0usize;
        for i in 1..=string_count {
            let cur = read_u32(&buf, string_offsets_off + i * 4) as usize;
            if cur < prev_str_off || cur > strings_len || !strings_str.is_char_boundary(cur) {
                return Err("corrupt string offset in card index".to_owned());
            }
            prev_str_off = cur;
        }
        if prev_str_off != strings_len {
            return Err("string offset table does not match arena length".to_owned());
        }

        let str_at = |id: u32| -> Result<&str, String> {
            let idx = id as usize;
            if idx >= string_count {
                return Err("string ID out of bounds".to_owned());
            }
            let start = read_u32(&buf, string_offsets_off + idx * 4) as usize;
            let end = read_u32(&buf, string_offsets_off + (idx + 1) * 4) as usize;
            Ok(&strings_str[start..end])
        };
        let check_opt = |id: u32| -> Result<(), String> {
            if id != NONE_ID && (id as usize) >= string_count {
                return Err("optional string ID out of bounds".to_owned());
            }
            Ok(())
        };

        // Validate color items & color sets.
        for i in 0..color_item_count {
            let id = read_u32(&buf, color_items_off + i * COLOR_ITEM_RECORD_LEN);
            if (id as usize) >= string_count {
                return Err("color item string ID out of bounds".to_owned());
            }
        }
        for i in 0..color_set_count {
            let base = color_sets_off + i * COLOR_SET_RECORD_LEN;
            let start = read_u32(&buf, base) as usize;
            let count = read_u32(&buf, base + 4) as usize;
            let end = start
                .checked_add(count)
                .ok_or_else(|| "color set span overflow".to_owned())?;
            if end > color_item_count {
                return Err("color set span out of bounds".to_owned());
            }
        }

        // Validate faces.
        for i in 0..face_count {
            let base = faces_off + i * FACE_RECORD_LEN;
            let _ = str_at(read_u32(&buf, base))?;
            check_opt(read_u32(&buf, base + 4))?;
            check_opt(read_u32(&buf, base + 8))?;
            check_opt(read_u32(&buf, base + 12))?;
        }

        // Validate cards and strict ascending oracle_id order.
        let mut prev_oid: Option<&str> = None;
        for i in 0..card_count {
            let base = cards_off + i * CARD_RECORD_LEN;
            let oid = str_at(read_u32(&buf, base))?;
            if let Some(prev) = prev_oid
                && oid <= prev
            {
                return Err("cards table not sorted by oracle_id".to_owned());
            }
            prev_oid = Some(oid);
            let _ = str_at(read_u32(&buf, base + 4))?;
            let _ = str_at(read_u32(&buf, base + 8))?;
            check_opt(read_u32(&buf, base + 12))?;
            check_opt(read_u32(&buf, base + 16))?;
            check_opt(read_u32(&buf, base + 20))?;
            check_opt(read_u32(&buf, base + 24))?;
            let color_set_idx = read_u32(&buf, base + 32);
            if color_set_idx != NONE_ID && (color_set_idx as usize) >= color_set_count {
                return Err("card color set index out of bounds".to_owned());
            }
            let face_start = read_u32(&buf, base + 36) as usize;
            let fcount = read_u16(&buf, base + 40) as usize;
            let face_end = face_start
                .checked_add(fcount)
                .ok_or_else(|| "card face span overflow".to_owned())?;
            if face_end > face_count {
                return Err("card face span out of bounds".to_owned());
            }
            let flags = read_u16(&buf, base + 42);
            if flags & !FLAG_HAS_CMC != 0 {
                return Err("unknown card flags in card index".to_owned());
            }
        }

        // Validate by_name and strict ascending name order.
        let mut prev_by_name: Option<&str> = None;
        for i in 0..by_name_count {
            let base = by_name_off + i * BY_NAME_RECORD_LEN;
            let name = str_at(read_u32(&buf, base))?;
            if let Some(prev) = prev_by_name
                && name <= prev
            {
                return Err("by_name table not sorted".to_owned());
            }
            prev_by_name = Some(name);
            let card_idx = read_u32(&buf, base + 4) as usize;
            if card_idx >= card_count {
                return Err("by_name card index out of bounds".to_owned());
            }
        }

        // Validate names and construct a single contiguous folded-name buffer.
        let mut total_display_bytes = 0usize;
        for i in 0..name_count {
            let display = str_at(read_u32(&buf, names_off + i * NAME_RECORD_LEN))?;
            total_display_bytes += display.len();
        }
        let mut folded_buf = Vec::with_capacity(total_display_bytes + 64);
        let mut folded_offsets = Vec::with_capacity(name_count + 1);
        folded_offsets.push(0u32);
        for i in 0..name_count {
            let display = str_at(read_u32(&buf, names_off + i * NAME_RECORD_LEN))?;
            if display.is_ascii() {
                folded_buf.extend(display.bytes().map(|b| b.to_ascii_lowercase()));
            } else {
                folded_buf.extend_from_slice(display.to_lowercase().as_bytes());
            }
            let end = u32::try_from(folded_buf.len())
                .map_err(|_| "folded name arena exceeds 4 GiB".to_owned())?;
            folded_offsets.push(end);
        }
        let folded_str = String::from_utf8(folded_buf)
            .map_err(|_| "folded name buffer is not valid UTF-8".to_owned())?;

        // Validate prefix_order permutation order and precompute 64-entry block minima.
        let block_count = name_count.div_ceil(PREFIX_BLOCK_SIZE);
        let mut prefix_block_min = vec![u32::MAX; block_count];
        let mut prev_prefix: Option<(&str, u32)> = None;
        for pos in 0..name_count {
            let idx = read_u32(&buf, prefix_order_off + pos * PREFIX_RECORD_LEN);
            if (idx as usize) >= name_count {
                return Err("prefix_order index out of bounds".to_owned());
            }
            let fstart = folded_offsets[idx as usize] as usize;
            let fend = folded_offsets[idx as usize + 1] as usize;
            let key = (&folded_str[fstart..fend], idx);
            if let Some(prev) = prev_prefix
                && key <= prev
            {
                return Err("prefix_order table not sorted".to_owned());
            }
            prev_prefix = Some(key);
            let block = pos / PREFIX_BLOCK_SIZE;
            if idx < prefix_block_min[block] {
                prefix_block_min[block] = idx;
            }
        }

        // Validate trigrams and every varint-delta posting list end-to-end.
        let mut prev_key: Option<u32> = None;
        let mut prev_poff = 0usize;
        for i in 0..trigram_count {
            let base = trigrams_off + i * TRIGRAM_RECORD_LEN;
            let key = read_u32(&buf, base);
            if key > 0x00FF_FFFF {
                return Err("trigram key out of 24-bit range".to_owned());
            }
            if let Some(prev) = prev_key
                && key <= prev
            {
                return Err("trigrams table not sorted".to_owned());
            }
            prev_key = Some(key);
            let poff = read_u32(&buf, base + 4) as usize;
            if poff < prev_poff || poff > postings_len {
                return Err("trigram posting offset out of bounds".to_owned());
            }
            prev_poff = poff;
        }
        for i in 0..trigram_count {
            let base = trigrams_off + i * TRIGRAM_RECORD_LEN;
            let poff = read_u32(&buf, base + 4) as usize;
            let count = read_u32(&buf, base + 8) as usize;
            let pend = if i + 1 < trigram_count {
                read_u32(&buf, trigrams_off + (i + 1) * TRIGRAM_RECORD_LEN + 4) as usize
            } else {
                postings_len
            };
            let slice = &buf[postings_off + poff..postings_off + pend];
            let mut iter = PostingIter::new(slice, name_count);
            let mut decoded = 0usize;
            while iter.next().is_some() {
                decoded += 1;
            }
            if decoded != count || iter.pos != slice.len() {
                return Err("corrupt trigram posting list".to_owned());
            }
        }

        let mut materialized = Vec::with_capacity(card_count);
        materialized.resize_with(card_count, OnceLock::new);

        Ok(Self {
            buf,
            card_count,
            face_count,
            color_set_count,
            color_item_count,
            by_name_count,
            name_count,
            trigram_count,
            string_count,
            cards_off,
            faces_off,
            color_sets_off,
            color_items_off,
            by_name_off,
            names_off,
            prefix_order_off,
            trigrams_off,
            postings_off,
            postings_len,
            string_offsets_off,
            strings_off,
            folded_str,
            folded_offsets,
            prefix_block_min,
            materialized: materialized.into_boxed_slice(),
        })
    }

    #[inline]
    fn string_bytes_by_id(&self, id: u32) -> &[u8] {
        debug_assert!((id as usize) < self.string_count);
        let idx = id as usize;
        let start = read_u32(&self.buf, self.string_offsets_off + idx * 4) as usize;
        let end = read_u32(&self.buf, self.string_offsets_off + (idx + 1) * 4) as usize;
        &self.buf[self.strings_off + start..self.strings_off + end]
    }

    #[inline]
    fn string_by_id(&self, id: u32) -> &str {
        std::str::from_utf8(self.string_bytes_by_id(id)).expect("validated UTF-8 string entry")
    }

    #[inline]
    fn opt_string(&self, id: u32) -> Option<String> {
        (id != NONE_ID).then(|| self.string_by_id(id).to_owned())
    }

    #[inline]
    fn display_name(&self, display_idx: u32) -> &str {
        let str_id = read_u32(
            &self.buf,
            self.names_off + (display_idx as usize) * NAME_RECORD_LEN,
        );
        self.string_by_id(str_id)
    }

    #[inline]
    fn folded_name(&self, display_idx: u32) -> &str {
        let idx = display_idx as usize;
        let start = self.folded_offsets[idx] as usize;
        let end = self.folded_offsets[idx + 1] as usize;
        &self.folded_str[start..end]
    }

    #[inline]
    fn prefix_idx(&self, pos: usize) -> u32 {
        read_u32(&self.buf, self.prefix_order_off + pos * PREFIX_RECORD_LEN)
    }

    fn card_by_idx(&self, card_idx: usize) -> &CardInfo {
        self.materialized[card_idx].get_or_init(|| Box::new(self.decode_card(card_idx)))
    }

    fn decode_card(&self, card_idx: usize) -> CardInfo {
        debug_assert!(card_idx < self.card_count);
        let base = self.cards_off + card_idx * CARD_RECORD_LEN;
        let oracle_id = self.string_by_id(read_u32(&self.buf, base)).to_owned();
        let layout = self.string_by_id(read_u32(&self.buf, base + 4)).to_owned();
        let name = self.string_by_id(read_u32(&self.buf, base + 8)).to_owned();
        let type_line = self.opt_string(read_u32(&self.buf, base + 12));
        let mana_cost = self.opt_string(read_u32(&self.buf, base + 16));
        let oracle_text = self.opt_string(read_u32(&self.buf, base + 20));
        let rarity = self.opt_string(read_u32(&self.buf, base + 24));
        let cmc_bits = read_u32(&self.buf, base + 28);
        let color_set_idx = read_u32(&self.buf, base + 32);
        let face_start = read_u32(&self.buf, base + 36) as usize;
        let fcount = read_u16(&self.buf, base + 40) as usize;
        let flags = read_u16(&self.buf, base + 42);

        let cmc = (flags & FLAG_HAS_CMC != 0).then(|| f32::from_bits(cmc_bits));

        let colors = if color_set_idx == NONE_ID {
            None
        } else {
            debug_assert!((color_set_idx as usize) < self.color_set_count);
            let cs_base = self.color_sets_off + (color_set_idx as usize) * COLOR_SET_RECORD_LEN;
            let start = read_u32(&self.buf, cs_base) as usize;
            let count = read_u32(&self.buf, cs_base + 4) as usize;
            debug_assert!(start + count <= self.color_item_count);
            let mut cols = Vec::with_capacity(count);
            for j in 0..count {
                let sid = read_u32(
                    &self.buf,
                    self.color_items_off + (start + j) * COLOR_ITEM_RECORD_LEN,
                );
                cols.push(self.string_by_id(sid).to_owned());
            }
            Some(cols)
        };

        debug_assert!(face_start + fcount <= self.face_count);
        let mut card_faces = Vec::with_capacity(fcount);
        for j in 0..fcount {
            let fbase = self.faces_off + (face_start + j) * FACE_RECORD_LEN;
            card_faces.push(Face {
                name: self.string_by_id(read_u32(&self.buf, fbase)).to_owned(),
                type_line: self.opt_string(read_u32(&self.buf, fbase + 4)),
                mana_cost: self.opt_string(read_u32(&self.buf, fbase + 8)),
                oracle_text: self.opt_string(read_u32(&self.buf, fbase + 12)),
            });
        }

        CardInfo {
            oracle_id,
            layout,
            name,
            type_line,
            mana_cost,
            oracle_text,
            rarity,
            colors,
            cmc,
            card_faces,
        }
    }

    fn info_by_id(&self, oracle_id: &str) -> Option<&CardInfo> {
        let needle = oracle_id.as_bytes();
        let mut lo = 0usize;
        let mut hi = self.card_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let sid = read_u32(&self.buf, self.cards_off + mid * CARD_RECORD_LEN);
            match self.string_bytes_by_id(sid).cmp(needle) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => return Some(self.card_by_idx(mid)),
            }
        }
        None
    }

    fn info_by_name(&self, name: &str) -> Option<&CardInfo> {
        let needle = name.as_bytes();
        let mut lo = 0usize;
        let mut hi = self.by_name_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let base = self.by_name_off + mid * BY_NAME_RECORD_LEN;
            let sid = read_u32(&self.buf, base);
            match self.string_bytes_by_id(sid).cmp(needle) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let card_idx = read_u32(&self.buf, base + 4) as usize;
                    return Some(self.card_by_idx(card_idx));
                }
            }
        }
        None
    }

    fn lookup_trigram(&self, key: u32) -> Option<TrigramEntry> {
        let mut lo = 0usize;
        let mut hi = self.trigram_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let base = self.trigrams_off + mid * TRIGRAM_RECORD_LEN;
            let k = read_u32(&self.buf, base);
            match k.cmp(&key) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let postings_off = read_u32(&self.buf, base + 4) as usize;
                    let count = read_u32(&self.buf, base + 8);
                    let postings_end = if mid + 1 < self.trigram_count {
                        read_u32(
                            &self.buf,
                            self.trigrams_off + (mid + 1) * TRIGRAM_RECORD_LEN + 4,
                        ) as usize
                    } else {
                        self.postings_len
                    };
                    return Some(TrigramEntry {
                        postings_off,
                        postings_end,
                        count,
                    });
                }
            }
        }
        None
    }

    fn posting_slice(&self, entry: TrigramEntry) -> &[u8] {
        &self.buf[self.postings_off + entry.postings_off..self.postings_off + entry.postings_end]
    }

    fn prefix_bounds(&self, folded: &str) -> (usize, usize) {
        let mut lo = 0usize;
        let mut hi = self.name_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.folded_name(self.prefix_idx(mid)) < folded {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let start = lo;
        let mut hi = self.name_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.folded_name(self.prefix_idx(mid)).starts_with(folded) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        (start, lo)
    }

    fn suggestions<'a>(&'a self, folded: &str, limit: usize) -> Vec<&'a str> {
        if folded.is_empty() || limit == 0 || self.name_count == 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(limit.min(32));

        // Phase 1: Prefix matches ordered by ascending display_idx.
        let (lo, hi) = self.prefix_bounds(folded);
        if lo < hi {
            let mut top: Vec<u32> = Vec::with_capacity(limit.min(hi - lo));
            let consider = |top: &mut Vec<u32>, idx: u32| {
                if top.len() < limit {
                    let pos = top.partition_point(|&x| x < idx);
                    top.insert(pos, idx);
                } else if idx < top[limit - 1] {
                    let pos = top.partition_point(|&x| x < idx);
                    top.pop();
                    top.insert(pos, idx);
                }
            };

            let span = hi - lo;
            if span <= PREFIX_BLOCK_SIZE {
                for pos in lo..hi {
                    consider(&mut top, self.prefix_idx(pos));
                }
            } else {
                let first_block = lo.div_ceil(PREFIX_BLOCK_SIZE);
                let head_end = (first_block * PREFIX_BLOCK_SIZE).min(hi);
                for pos in lo..head_end {
                    consider(&mut top, self.prefix_idx(pos));
                }
                let last_block = hi / PREFIX_BLOCK_SIZE;
                for block in first_block..last_block {
                    let cutoff = if top.len() == limit {
                        top[limit - 1]
                    } else {
                        u32::MAX
                    };
                    if self.prefix_block_min[block] >= cutoff {
                        continue;
                    }
                    let bstart = block * PREFIX_BLOCK_SIZE;
                    for pos in bstart..bstart + PREFIX_BLOCK_SIZE {
                        consider(&mut top, self.prefix_idx(pos));
                    }
                }
                let tail_start = (last_block * PREFIX_BLOCK_SIZE).max(head_end);
                for pos in tail_start..hi {
                    consider(&mut top, self.prefix_idx(pos));
                }
            }

            for idx in top {
                out.push(self.display_name(idx));
            }
            if out.len() >= limit {
                return out;
            }
        }

        // Phase 2: Non-prefix substring matches ordered by ascending display_idx.
        let qbytes = folded.as_bytes();
        if qbytes.len() < 3 {
            for idx in 0..self.name_count as u32 {
                let f = self.folded_name(idx);
                if !f.starts_with(folded) && f.contains(folded) {
                    out.push(self.display_name(idx));
                    if out.len() >= limit {
                        break;
                    }
                }
            }
            return out;
        }

        // Pick the two shortest distinct trigram posting lists for the query.
        let mut best0: Option<(u32, TrigramEntry)> = None;
        let mut best1: Option<(u32, TrigramEntry)> = None;
        for w in qbytes.windows(3) {
            let key = (u32::from(w[0]) << 16) | (u32::from(w[1]) << 8) | u32::from(w[2]);
            if best0.is_some_and(|(k, _)| k == key) || best1.is_some_and(|(k, _)| k == key) {
                continue;
            }
            let Some(entry) = self.lookup_trigram(key) else {
                // Any missing trigram guarantees zero substring matches.
                return out;
            };
            match best0 {
                None => best0 = Some((key, entry)),
                Some((k0, e0)) if entry.count < e0.count => {
                    best1 = Some((k0, e0));
                    best0 = Some((key, entry));
                }
                Some(_) => {
                    if best1.is_none_or(|(_, e1)| entry.count < e1.count) {
                        best1 = Some((key, entry));
                    }
                }
            }
        }

        let Some((_, first)) = best0 else {
            return out;
        };

        let mut consider_candidate = |idx: u32| -> bool {
            let f = self.folded_name(idx);
            if !f.starts_with(folded) && f.contains(folded) {
                out.push(self.display_name(idx));
                return out.len() >= limit;
            }
            false
        };

        match best1 {
            Some((_, second)) if first.count > 32 => {
                let mut iter_a = PostingIter::new(self.posting_slice(first), self.name_count);
                let mut iter_b = PostingIter::new(self.posting_slice(second), self.name_count);
                let mut a = iter_a.next();
                let mut b = iter_b.next();
                while let (Some(ia), Some(ib)) = (a, b) {
                    match ia.cmp(&ib) {
                        std::cmp::Ordering::Less => a = iter_a.next(),
                        std::cmp::Ordering::Greater => b = iter_b.next(),
                        std::cmp::Ordering::Equal => {
                            if consider_candidate(ia) {
                                break;
                            }
                            a = iter_a.next();
                            b = iter_b.next();
                        }
                    }
                }
            }
            _ => {
                for idx in PostingIter::new(self.posting_slice(first), self.name_count) {
                    if consider_candidate(idx) {
                        break;
                    }
                }
            }
        }

        out
    }
}

fn defined_cards() -> &'static BTreeSet<String> {
    static DEFINED: OnceLock<BTreeSet<String>> = OnceLock::new();
    DEFINED.get_or_init(|| {
        mtg_cards::turn_scenario_definitions()
            .iter()
            .filter(|(_, definition)| mtg_runner::matches::is_deck_definition(definition))
            .map(|(name, _)| name.clone())
            .collect()
    })
}

fn gunzip_index(bytes: &[u8]) -> io::Result<Vec<u8>> {
    // Gzip stores uncompressed size mod 2^32 in its final 4 bytes. Use a bounded
    // hint to allocate the contiguous arena once without growth reallocations.
    let hint = if bytes.len() >= 18 {
        let isize = u32::from_le_bytes(bytes[bytes.len() - 4..].try_into().unwrap()) as usize;
        isize.min(MAX_PREALLOC_BYTES)
    } else {
        0
    };
    let mut out = Vec::with_capacity(hint);
    let mut decoder = GzDecoder::new(bytes);
    decoder.read_to_end(&mut out)?;
    Ok(out)
}

pub struct CardIndex {
    data: IndexData,
    pub metadata_error: Option<String>,
}

impl CardIndex {
    /// Build in a background thread. The UI only polls the receiver and looks
    /// up existing entries. Wake the frame loop after sending the index.
    pub fn spawn(wake: impl FnOnce() + Send + 'static) -> io::Result<Receiver<Arc<Self>>> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("card-index".into())
            .spawn(move || {
                let bytes = include_bytes!("../../../../data/oracle/card-index.bin.gz");
                static INDEX: OnceLock<Arc<CardIndex>> = OnceLock::new();
                let index = INDEX
                    .get_or_init(|| Arc::new(Self::from_gzip(bytes)))
                    .clone();
                if tx.send(index).is_ok() {
                    wake();
                }
            })?;
        Ok(rx)
    }

    fn from_gzip(bytes: &[u8]) -> Self {
        match gunzip_index(bytes)
            .map_err(|err| err.to_string())
            .and_then(BinaryIndex::parse)
        {
            Ok(binary) => Self {
                data: IndexData::Binary(Box::new(binary)),
                metadata_error: None,
            },
            Err(err) => Self::fallback(err),
        }
    }

    #[cfg(test)]
    fn from_binary(bytes: Vec<u8>) -> Self {
        match BinaryIndex::parse(bytes) {
            Ok(binary) => Self {
                data: IndexData::Binary(Box::new(binary)),
                metadata_error: None,
            },
            Err(err) => Self::fallback(err),
        }
    }

    fn fallback(err: String) -> Self {
        let names = mtg_cards::nameable_card_names()
            .iter()
            .map(|name| (name.to_lowercase(), name.clone()))
            .collect();
        Self {
            data: IndexData::Fallback(FallbackIndex { names }),
            metadata_error: Some(format!("Incomplete card metadata. {err}")),
        }
    }

    /// Keep exact spellings in the payload. Prefix matches precede substrings.
    pub fn suggestions(&self, query: &str, limit: usize) -> Vec<&str> {
        let trimmed = query.trim();
        if trimmed.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut stack = [0u8; 64];
        let owned;
        let folded: &str = if trimmed.is_ascii() && trimmed.len() <= stack.len() {
            for (dst, &b) in stack.iter_mut().zip(trimmed.as_bytes()) {
                *dst = b.to_ascii_lowercase();
            }
            std::str::from_utf8(&stack[..trimmed.len()]).expect("ASCII is valid UTF-8")
        } else {
            owned = trimmed.to_lowercase();
            &owned
        };
        match &self.data {
            IndexData::Binary(bin) => bin.suggestions(folded, limit),
            IndexData::Fallback(fb) => {
                let matches = |prefix| {
                    fb.names.iter().filter_map(move |(key, name)| {
                        (key.starts_with(folded) == prefix && key.contains(folded))
                            .then_some(name.as_str())
                    })
                };
                matches(true).chain(matches(false)).take(limit).collect()
            }
        }
    }

    pub fn info(&self, name: &str) -> Option<&CardInfo> {
        match &self.data {
            IndexData::Binary(bin) => bin.info_by_name(name),
            IndexData::Fallback(_) => None,
        }
    }

    /// Prefer an explicit identity when consulting the selected play catalog.
    /// A catalog alias may have no entry in the public naming list.
    pub fn lookup<'a>(&'a self, name: &str, catalog: Option<&'a Catalog>) -> Lookup<'a> {
        let verdict = catalog.and_then(|c| c.cards.get(name));
        let metadata = match verdict.and_then(|v| v.oracle_id.as_ref()) {
            Some(id) => match &self.data {
                IndexData::Binary(bin) => bin.info_by_id(id),
                IndexData::Fallback(_) => None,
            },
            None => self.info(name),
        };
        Lookup {
            metadata,
            verdict,
            defined: defined_cards().contains(name),
        }
    }
}

pub struct Lookup<'a> {
    pub metadata: Option<&'a CardInfo>,
    pub verdict: Option<&'a Card>,
    pub defined: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear_suggestions<'a>(bin: &'a BinaryIndex, query: &str, limit: usize) -> Vec<&'a str> {
        let folded = query.trim().to_lowercase();
        if folded.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for idx in 0..bin.name_count as u32 {
            if bin.folded_name(idx).starts_with(&folded) {
                out.push(bin.display_name(idx));
                if out.len() >= limit {
                    return out;
                }
            }
        }
        for idx in 0..bin.name_count as u32 {
            let f = bin.folded_name(idx);
            if !f.starts_with(&folded) && f.contains(&folded) {
                out.push(bin.display_name(idx));
                if out.len() >= limit {
                    return out;
                }
            }
        }
        out
    }

    #[test]
    fn exact_names_survive_missing_metadata() {
        let index = CardIndex::from_gzip(&b"bad metadata"[..]);
        assert!(index.metadata_error.is_some());
        assert_eq!(index.suggestions(" lightning bOlT ", 1), ["Lightning Bolt"]);
        let forest = index.lookup("Forest", None);
        assert!(forest.defined);
        assert!(forest.metadata.is_none() && forest.verdict.is_none());
    }

    #[test]
    fn corrupt_and_truncated_binary_buffers_fail_safely_without_panics() {
        let raw_gz = include_bytes!("../../../../data/oracle/card-index.bin.gz");
        let valid = gunzip_index(raw_gz).unwrap();

        // Empty, tiny, bad magic, bad version, nonzero reserved field, trailing bytes.
        for bad in [
            Vec::new(),
            vec![0u8; 12],
            vec![0u8; HEADER_LEN],
            {
                let mut v = valid[..HEADER_LEN].to_vec();
                v[0..4].copy_from_slice(b"NOPE");
                v
            },
            {
                let mut v = valid.clone();
                v[4..8].copy_from_slice(&99u32.to_le_bytes());
                v
            },
            {
                let mut v = valid.clone();
                v[48..52].copy_from_slice(&1u32.to_le_bytes());
                v
            },
            {
                let mut v = valid.clone();
                v.push(0);
                v
            },
            // Truncated mid-cards, mid-names, mid-postings, mid-strings.
            valid[..HEADER_LEN + 20].to_vec(),
            valid[..valid.len() / 2].to_vec(),
            valid[..valid.len() - 1].to_vec(),
            // Invalid UTF-8 in the string arena.
            {
                let mut v = valid.clone();
                let last = v.len() - 1;
                v[last] = 0xFF;
                v
            },
            // Corrupt postings byte (truncated continuation bit at end of postings).
            {
                let mut v = valid.clone();
                let bin = BinaryIndex::parse(valid.clone()).unwrap();
                if bin.postings_len > 0 {
                    v[bin.postings_off + bin.postings_len - 1] = 0xFF;
                }
                v
            },
        ] {
            let idx = CardIndex::from_binary(bad);
            assert!(idx.metadata_error.is_some());
            assert!(idx.info("Lightning Bolt").is_none());
            assert_eq!(idx.suggestions("Lightning Bolt", 1), ["Lightning Bolt"]);
        }

        // Truncated gzip stream also falls back cleanly.
        let trunc_gz = CardIndex::from_gzip(&raw_gz[..raw_gz.len() / 3]);
        assert!(trunc_gz.metadata_error.is_some());
        assert_eq!(trunc_gz.suggestions("Island", 1), ["Island"]);
    }

    #[test]
    fn card_info_and_faces_cover_all_layouts_and_exclusions() {
        let index = CardIndex::spawn(|| {}).unwrap().recv().unwrap();
        assert!(index.metadata_error.is_none(), "{:?}", index.metadata_error);

        // Single-face card.
        let bolt = index.info("Lightning Bolt").unwrap();
        assert_eq!(bolt.layout, "normal");
        assert_eq!(bolt.name, "Lightning Bolt");
        assert_eq!(bolt.mana_cost.as_deref(), Some("{R}"));
        assert_eq!(bolt.type_line.as_deref(), Some("Instant"));
        assert_eq!(bolt.colors.as_deref(), Some(&["R".to_owned()][..]));
        assert_eq!(bolt.cmc, Some(1.0));
        assert!(bolt.card_faces.is_empty());

        // Split card.
        let fire_ice = index.info("Fire // Ice").unwrap();
        assert_eq!(fire_ice.layout, "split");
        assert_eq!(fire_ice.card_faces.len(), 2);
        assert_eq!(fire_ice.card_faces[0].name, "Fire");
        assert_eq!(fire_ice.card_faces[1].name, "Ice");
        assert!(index.info("Fire").is_none());
        assert_eq!(index.info("Ice").unwrap().oracle_id, fire_ice.oracle_id);

        // Adventure card.
        let borrower = index.info("Brazen Borrower // Petty Theft").unwrap();
        assert_eq!(borrower.layout, "adventure");
        assert_eq!(borrower.card_faces.len(), 2);
        assert_eq!(borrower.card_faces[0].name, "Brazen Borrower");
        assert_eq!(borrower.card_faces[1].name, "Petty Theft");
        assert_eq!(
            index.info("Petty Theft").unwrap().oracle_id,
            borrower.oracle_id
        );

        // MDFC card.
        let sink = index.info("Sink into Stupor // Soporific Springs").unwrap();
        assert_eq!(sink.layout, "modal_dfc");
        assert_eq!(sink.card_faces.len(), 2);
        assert_eq!(
            index.info("Soporific Springs").unwrap().oracle_id,
            sink.oracle_id
        );

        // Transform card.
        let delver = index.info("Delver of Secrets").unwrap();
        assert_eq!(delver.layout, "transform");
        assert_eq!(delver.card_faces.len(), 2);
        assert_eq!(delver.card_faces[1].name, "Insectile Aberration");
        assert_eq!(
            index.info("Insectile Aberration").unwrap().oracle_id,
            delver.oracle_id
        );

        // Excluded layouts (tokens, emblems, art series, front cards) are absent.
        assert!(index.info("Treasure").is_none());
        assert!(index.info("Elspeth, Knight-Errant Emblem").is_none());
    }

    #[test]
    fn suggestions_match_linear_reference_across_diverse_queries() {
        let index = CardIndex::spawn(|| {}).unwrap().recv().unwrap();
        let IndexData::Binary(bin) = &index.data else {
            panic!("expected binary index");
        };

        let long_query = "a".repeat(120);
        let queries = [
            "",
            "   ",
            "a",
            "b",
            "s",
            "z",
            "0",
            "-",
            "'",
            "//",
            "li",
            "bo",
            "fi",
            "qx",
            "of",
            "ai",
            "ad",
            "bf",
            "lig",
            "bolt",
            "delver",
            "lightning bolt",
            " LIGHTNING bOlT ",
            "fire // ice",
            "// ice",
            "aberration",
            "of the",
            "petty theft",
            "b.f.m.",
            "s.n.o.t.",
            "é",
            "adé",
            "dûr",
            "barad-dûr",
            "ñ",
            "araña",
            "É",
            "Ó",
            "—",
            "zzz_no_match",
            "🔥🔥🔥",
            "日本語",
            long_query.as_str(),
        ];

        for query in queries {
            for limit in [0, 1, 8, 25] {
                assert_eq!(
                    index.suggestions(query, limit),
                    linear_suggestions(bin, query, limit),
                    "mismatch for query={query:?} limit={limit}"
                );
            }
        }
    }
}
