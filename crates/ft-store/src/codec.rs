//! FTCOL v2 writer/reader.
//!
//! Layout (little-endian):
//! ```text
//! [0:8]      b"FTCOL\x01\x00\x00"
//! [8:16]     i64 header_offset
//! [16:H]     row-group data blocks
//! [H:H+8]    i64 header_len
//! [H+8:]     UTF-8 JSON header
//! ```

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ft_domain::{CellValue, ColumnData, SeriesStats};
use ft_io::value::{classify_cell, legacy_numeric_value};
use ft_io::ParsedCell;
use ft_stats::compute_stats_for_column;

use crate::cache::{absolute_path, source_fingerprint};
use crate::error::StorageError;
use crate::header::{
    ColumnMeta, Header, RowMeta, Segment, DEFAULT_GROUP_BYTES, DICT_NULL, FORMAT_VERSION, MAGIC,
    MAGIC_LEN, MAX_SCALE_DECIMALS, UUT_NULL,
};

#[derive(Clone, Debug, Default)]
pub struct RowInput {
    pub values: Vec<Option<String>>,
    pub result: Option<String>,
    pub uut: Option<String>,
    pub site: Option<String>,
    pub hard_bin: Option<String>,
    pub soft_bin: Option<String>,
}

#[derive(Clone, Debug)]
pub struct BuildRequest<'a> {
    pub cache_path: &'a Path,
    pub source_path: &'a Path,
    pub item_numbers: &'a [i64],
    pub rows: &'a [RowInput],
    pub preserve_strings: bool,
    pub group_bytes: usize,
}

impl<'a> BuildRequest<'a> {
    pub fn new(
        cache_path: &'a Path,
        source_path: &'a Path,
        item_numbers: &'a [i64],
        rows: &'a [RowInput],
    ) -> Self {
        Self {
            cache_path,
            source_path,
            item_numbers,
            rows,
            preserve_strings: false,
            group_bytes: DEFAULT_GROUP_BYTES,
        }
    }
}

#[derive(Clone, Debug)]
struct ColumnStat {
    n_values: usize,
    null_count: usize,
    all_int: bool,
    max_decimals: usize,
    min_val: Option<f64>,
    max_val: Option<f64>,
    has_str: bool,
    force_f64: bool,
}

impl Default for ColumnStat {
    fn default() -> Self {
        Self {
            n_values: 0,
            null_count: 0,
            all_int: true,
            max_decimals: 0,
            min_val: None,
            max_val: None,
            has_str: false,
            force_f64: false,
        }
    }
}

impl ColumnStat {
    fn update(&mut self, text: Option<&str>, preserve_strings: bool) {
        match classify_cell(text) {
            ParsedCell::Null => {
                self.null_count += 1;
            }
            ParsedCell::Text(_) => {
                if preserve_strings {
                    self.has_str = true;
                    return;
                }
                let Some(num) = legacy_numeric_value(text.unwrap_or("")) else {
                    self.null_count += 1;
                    return;
                };
                self.force_f64 = true;
                self.all_int = false;
                self.record(num);
            }
            ParsedCell::Float(v) => {
                self.force_f64 = true;
                self.all_int = false;
                self.record(v);
            }
            ParsedCell::Bool(v) => {
                self.all_int = false;
                self.record(if v { 1.0 } else { 0.0 });
            }
            ParsedCell::Decimal(v, decimals) => {
                self.all_int = false;
                self.max_decimals = self.max_decimals.max(decimals);
                self.record(v);
            }
            ParsedCell::Int(v) => self.record(v as f64),
        }
    }

    fn record(&mut self, value: f64) {
        self.min_val = Some(self.min_val.map_or(value, |m| m.min(value)));
        self.max_val = Some(self.max_val.map_or(value, |m| m.max(value)));
        self.n_values += 1;
    }
}

fn decide_encoding(stat: &ColumnStat) -> (&'static str, i64) {
    if stat.n_values == 0 || stat.force_f64 {
        return ("f8", 1);
    }
    let mut scale = 1i64;
    if !stat.all_int {
        if stat.max_decimals > MAX_SCALE_DECIMALS {
            return ("f8", 1);
        }
        scale = 10i64.pow(stat.max_decimals as u32);
    }
    let lo = stat.min_val.unwrap_or(0.0) * scale as f64;
    let hi = stat.max_val.unwrap_or(0.0) * scale as f64;
    if lo >= i16::MIN as f64 && hi <= i16::MAX as f64 {
        ("i2", scale)
    } else if lo >= i32::MIN as f64 && hi <= i32::MAX as f64 {
        ("i4", scale)
    } else if lo >= i64::MIN as f64 && hi <= i64::MAX as f64 {
        ("i8", scale)
    } else {
        ("f8", 1)
    }
}

struct Vocab {
    map: HashMap<String, i16>,
    list: Vec<String>,
}

impl Vocab {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            list: Vec::new(),
        }
    }

    fn code_str(&mut self, value: Option<&str>) -> Result<i16, StorageError> {
        let s = value.unwrap_or("");
        if let Some(existing) = self.map.get(s) {
            return Ok(*existing);
        }
        if self.list.len() > 32766 {
            return Err(StorageError::Codec(
                "列式存储：取值种类过多（>32766），无法用 int16 编码".to_string(),
            ));
        }
        let code = self.list.len() as i16;
        self.map.insert(s.to_string(), code);
        self.list.push(s.to_string());
        Ok(code)
    }

    fn code_nullable(&mut self, value: Option<&str>) -> Result<i16, StorageError> {
        match value {
            None => Ok(DICT_NULL),
            Some(v) => self.code_str(Some(v)),
        }
    }

    fn code_empty_as_null(&mut self, value: Option<&str>) -> Result<i16, StorageError> {
        match value {
            None | Some("") => Ok(DICT_NULL),
            Some(v) => self.code_str(Some(v)),
        }
    }

    fn to_list(&self) -> Vec<String> {
        self.list.clone()
    }
}

fn parse_uut(text: Option<&str>) -> i32 {
    let Some(s) = text else {
        return UUT_NULL;
    };
    let s = s.trim();
    if s.is_empty() {
        return UUT_NULL;
    }
    s.parse::<f64>().map(|v| v as i32).unwrap_or(UUT_NULL)
}

fn packbits(mask: &[bool]) -> Vec<u8> {
    let mut out = vec![0u8; mask.len().div_ceil(8)];
    for (i, bit) in mask.iter().enumerate() {
        if *bit {
            out[i / 8] |= 1 << (7 - (i % 8));
        }
    }
    out
}

fn unpackbits(bytes: &[u8], n: usize) -> Vec<bool> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push((bytes[i / 8] & (1 << (7 - (i % 8)))) != 0);
    }
    out
}

fn write_blob(file: &mut File, bytes: &[u8]) -> Result<[i64; 2], StorageError> {
    let offset = file.stream_position()?;
    file.write_all(bytes)?;
    Ok([offset as i64, bytes.len() as i64])
}

fn write_i16(file: &mut File, values: &[i16]) -> Result<[i64; 2], StorageError> {
    let mut bytes = Vec::with_capacity(values.len() * 2);
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    write_blob(file, &bytes)
}

fn write_i32(file: &mut File, values: &[i32]) -> Result<[i64; 2], StorageError> {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    write_blob(file, &bytes)
}

fn encode_values(kind: &str, values: &[f64], scale: i64) -> Vec<u8> {
    match kind {
        "i2" => {
            let mut bytes = Vec::with_capacity(values.len() * 2);
            for v in values {
                let scaled = if v.is_nan() {
                    0i16
                } else {
                    (*v * scale as f64).round_ties_even() as i16
                };
                bytes.extend_from_slice(&scaled.to_le_bytes());
            }
            bytes
        }
        "i4" => {
            let mut bytes = Vec::with_capacity(values.len() * 4);
            for v in values {
                let scaled = if v.is_nan() {
                    0i32
                } else {
                    (*v * scale as f64).round_ties_even() as i32
                };
                bytes.extend_from_slice(&scaled.to_le_bytes());
            }
            bytes
        }
        "i8" => {
            let mut bytes = Vec::with_capacity(values.len() * 8);
            for v in values {
                let scaled = if v.is_nan() {
                    0i64
                } else {
                    (*v * scale as f64).round_ties_even() as i64
                };
                bytes.extend_from_slice(&scaled.to_le_bytes());
            }
            bytes
        }
        _ => {
            let mut bytes = Vec::with_capacity(values.len() * 8);
            for v in values {
                bytes.extend_from_slice(&(if v.is_nan() { 0.0 } else { *v }).to_le_bytes());
            }
            bytes
        }
    }
}

fn unique_temp_file(cache_path: &Path) -> Result<PathBuf, StorageError> {
    let dir = cache_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    std::fs::create_dir_all(&dir)?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Ok(dir.join(format!(".ftc-{}-{nanos}", std::process::id())))
}

pub fn build_store(request: &BuildRequest<'_>) -> Result<ColumnarStore, StorageError> {
    let n_items = request.item_numbers.len();
    let n_rows = request.rows.len();
    let mut stats: Vec<ColumnStat> = vec![ColumnStat::default(); n_items];
    let mut string_vocabs: HashMap<usize, Vocab> = HashMap::new();
    let mut result_vocab = Vocab::new();
    let mut hard_vocab = Vocab::new();
    let mut soft_vocab = Vocab::new();
    let mut site_vocab = Vocab::new();

    for row in request.rows {
        for (j, stat) in stats.iter_mut().enumerate() {
            let raw = row.values.get(j).and_then(|v| v.as_deref());
            stat.update(raw, request.preserve_strings);
            if request.preserve_strings && stat.has_str {
                string_vocabs.entry(j).or_insert_with(Vocab::new);
            }
            if request.preserve_strings {
                if let Some(vocab) = string_vocabs.get_mut(&j) {
                    if let ParsedCell::Text(s) = classify_cell(raw) {
                        vocab.code_str(Some(&s))?;
                    }
                }
            }
        }
        result_vocab.code_empty_as_null(row.result.as_deref())?;
        site_vocab.code_nullable(row.site.as_deref())?;
        hard_vocab.code_nullable(row.hard_bin.as_deref())?;
        soft_vocab.code_nullable(row.soft_bin.as_deref())?;
    }

    let mut kinds = Vec::with_capacity(n_items);
    let mut scales = Vec::with_capacity(n_items);
    for stat in &stats {
        let (kind, scale) = decide_encoding(stat);
        kinds.push(kind);
        scales.push(scale);
    }

    let group_rows = if n_items == 0 {
        1
    } else {
        (request.group_bytes / (n_items * 8)).max(1)
    };
    let group_rows = group_rows.min(n_rows.max(1)).max(1);

    let source_abs = absolute_path(request.source_path);
    let (source_size, source_mtime) = source_fingerprint(&source_abs)?;
    let header = Header {
        version: FORMAT_VERSION,
        n_rows,
        n_items,
        item_numbers: request.item_numbers.to_vec(),
        group_rows,
        source: crate::header::SourceInfo {
            path: source_abs.to_string_lossy().into_owned(),
            size: source_size,
            mtime: source_mtime,
        },
        columns: (0..n_items)
            .map(|j| ColumnMeta {
                item_number: request.item_numbers[j],
                kind: kinds[j].to_string(),
                scale: scales[j],
                null_count: stats[j].null_count,
                has_strings: stats[j].has_str,
                string_vocab: string_vocabs
                    .get(&j)
                    .map(Vocab::to_list)
                    .unwrap_or_default(),
                segments: Vec::new(),
            })
            .collect(),
        row_meta: RowMeta {
            result_vocab: result_vocab.to_list(),
            hard_bin_vocab: hard_vocab.to_list(),
            soft_bin_vocab: soft_vocab.to_list(),
            site_vocab: site_vocab.to_list(),
            result_segments: Vec::new(),
            site_segments: Vec::new(),
            uut_segments: Vec::new(),
            hard_bin_segments: Vec::new(),
            soft_bin_segments: Vec::new(),
        },
    };

    let temp_path = unique_temp_file(request.cache_path)?;
    let result = (|| -> Result<(), StorageError> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .read(true)
            .open(&temp_path)?;
        file.write_all(MAGIC)?;
        file.write_all(&0i64.to_le_bytes())?;

        let mut header = header;
        let mut start = 0usize;
        while start < n_rows {
            let end = (start + group_rows).min(n_rows);
            let rows = &request.rows[start..end];
            let mut num_cols: Vec<Vec<f64>> = vec![vec![f64::NAN; rows.len()]; n_items];
            let mut str_overlay: Vec<Vec<(i32, i16)>> = vec![Vec::new(); n_items];
            let mut result_codes = Vec::with_capacity(rows.len());
            let mut site_codes = Vec::with_capacity(rows.len());
            let mut uut_values = Vec::with_capacity(rows.len());
            let mut hard_codes = Vec::with_capacity(rows.len());
            let mut soft_codes = Vec::with_capacity(rows.len());

            for (r, row) in rows.iter().enumerate() {
                for j in 0..n_items {
                    let raw = row.values.get(j).and_then(|v| v.as_deref());
                    match classify_cell(raw) {
                        ParsedCell::Null => {}
                        ParsedCell::Text(s) => {
                            if request.preserve_strings {
                                if let Some(vocab) = string_vocabs.get_mut(&j) {
                                    let code = vocab.code_str(Some(&s))?;
                                    str_overlay[j].push((r as i32, code));
                                }
                            } else if let Some(num) = legacy_numeric_value(&s) {
                                num_cols[j][r] = num;
                            }
                        }
                        ParsedCell::Bool(v) => num_cols[j][r] = if v { 1.0 } else { 0.0 },
                        ParsedCell::Int(v) => num_cols[j][r] = v as f64,
                        ParsedCell::Decimal(v, _) | ParsedCell::Float(v) => num_cols[j][r] = v,
                    }
                }
                result_codes.push(result_vocab.code_empty_as_null(row.result.as_deref())?);
                site_codes.push(site_vocab.code_nullable(row.site.as_deref())?);
                uut_values.push(parse_uut(row.uut.as_deref()));
                hard_codes.push(hard_vocab.code_nullable(row.hard_bin.as_deref())?);
                soft_codes.push(soft_vocab.code_nullable(row.soft_bin.as_deref())?);
            }

            for j in 0..n_items {
                let col = &num_cols[j];
                let mask: Vec<bool> = col.iter().map(|v| v.is_nan()).collect();
                let payload = encode_values(kinds[j], col, scales[j]);
                let values = write_blob(&mut file, &payload)?;
                let bitmap = if mask.iter().any(|v| *v) {
                    Some(write_blob(&mut file, &packbits(&mask))?)
                } else {
                    None
                };
                let (str_rows, str_codes) = if let Some(pairs) = str_overlay.get(j) {
                    if pairs.is_empty() {
                        (None, None)
                    } else {
                        let rows: Vec<i32> = pairs.iter().map(|(r, _)| *r).collect();
                        let codes: Vec<i16> = pairs.iter().map(|(_, c)| *c).collect();
                        (
                            Some(write_i32(&mut file, &rows)?),
                            Some(write_i16(&mut file, &codes)?),
                        )
                    }
                } else {
                    (None, None)
                };
                header.columns[j].segments.push(Segment {
                    values,
                    bitmap,
                    str_rows,
                    str_codes,
                });
            }

            header
                .row_meta
                .result_segments
                .push(write_i16(&mut file, &result_codes)?);
            header
                .row_meta
                .site_segments
                .push(write_i16(&mut file, &site_codes)?);
            header
                .row_meta
                .uut_segments
                .push(write_i32(&mut file, &uut_values)?);
            header
                .row_meta
                .hard_bin_segments
                .push(write_i16(&mut file, &hard_codes)?);
            header
                .row_meta
                .soft_bin_segments
                .push(write_i16(&mut file, &soft_codes)?);

            start = end;
        }

        let header_offset = file.stream_position()?;
        let payload = serde_json::to_vec(&header)?;
        file.write_all(&(payload.len() as i64).to_le_bytes())?;
        file.write_all(&payload)?;
        file.seek(SeekFrom::Start(MAGIC_LEN as u64))?;
        file.write_all(&(header_offset as i64).to_le_bytes())?;
        file.flush()?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = result {
        let _ = std::fs::remove_file(&temp_path);
        return Err(err);
    }

    if request.cache_path.exists() {
        // Windows cannot atomically replace an open/existing file. Removing
        // first is acceptable for a cache; a partial write is never published.
        std::fs::remove_file(request.cache_path)?;
    }
    std::fs::rename(&temp_path, request.cache_path)?;
    ColumnarStore::open(request.cache_path, Some(request.source_path))
}

pub struct ColumnarStore {
    path: PathBuf,
    header: Header,
    file: Mutex<File>,
}

impl ColumnarStore {
    pub fn open(path: impl AsRef<Path>, source_path: Option<&Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        let mut file = File::open(&path)?;
        let mut magic = [0u8; MAGIC_LEN];
        file.read_exact(&mut magic)?;
        if &magic != MAGIC {
            return Err(StorageError::InvalidMagic);
        }
        let mut off = [0u8; 8];
        file.read_exact(&mut off)?;
        let header_offset = i64::from_le_bytes(off);
        file.seek(SeekFrom::Start(header_offset as u64))?;
        let mut len = [0u8; 8];
        file.read_exact(&mut len)?;
        let header_len = i64::from_le_bytes(len).max(0) as usize;
        let mut payload = vec![0u8; header_len];
        file.read_exact(&mut payload)?;
        let header: Header = serde_json::from_slice(&payload)?;
        if header.version != FORMAT_VERSION {
            return Err(StorageError::UnsupportedVersion(header.version));
        }
        if let Some(source) = source_path {
            let (size, mtime) = source_fingerprint(source)?;
            if header.source.size != size || (header.source.mtime - mtime).abs() > 1e-6 {
                return Err(StorageError::SourceChanged);
            }
        }
        Ok(Self {
            path,
            header,
            file: Mutex::new(file),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn header(&self) -> &Header {
        &self.header
    }

    pub fn n_rows(&self) -> usize {
        self.header.n_rows
    }

    pub fn n_items(&self) -> usize {
        self.header.n_items
    }

    pub fn item_numbers(&self) -> Vec<i64> {
        self.header.item_numbers.clone()
    }

    pub fn column_meta(&self, index: usize) -> Option<&ColumnMeta> {
        self.header.columns.get(index)
    }

    pub fn read_column(&self, index: usize) -> Result<ColumnData, StorageError> {
        let info = self
            .header
            .columns
            .get(index)
            .ok_or_else(|| StorageError::Codec(format!("column {index} out of range")))?;
        let n = self.header.n_rows;
        let mut out = vec![f64::NAN; n];
        let mut pos = 0usize;
        let scale = info.scale as f64;
        let item_size = match info.kind.as_str() {
            "i2" => 2,
            "i4" => 4,
            "i8" | "f8" => 8,
            _ => return Err(StorageError::Codec(format!("unknown kind {}", info.kind))),
        };

        for seg in &info.segments {
            let raw = self.read_segment(seg.values)?;
            let n_here = raw.len() / item_size;
            let mut values = Vec::with_capacity(n_here);
            match info.kind.as_str() {
                "i2" => {
                    for c in raw.chunks_exact(2) {
                        values.push(i16::from_le_bytes([c[0], c[1]]) as f64 / scale);
                    }
                }
                "i4" => {
                    for c in raw.chunks_exact(4) {
                        values.push(i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64 / scale);
                    }
                }
                "i8" => {
                    for c in raw.chunks_exact(8) {
                        values.push(
                            i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]])
                                as f64
                                / scale,
                        );
                    }
                }
                "f8" => {
                    for c in raw.chunks_exact(8) {
                        values.push(f64::from_le_bytes([
                            c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7],
                        ]));
                    }
                }
                _ => unreachable!(),
            }
            if let Some(bitmap) = seg.bitmap {
                let packed = self.read_segment(bitmap)?;
                let mask = unpackbits(&packed, n_here);
                for (v, m) in values.iter_mut().zip(mask) {
                    if m {
                        *v = f64::NAN;
                    }
                }
            }
            if pos + n_here > n {
                return Err(StorageError::Corrupt(
                    "column segment exceeds row count".into(),
                ));
            }
            out[pos..pos + n_here].copy_from_slice(&values);
            pos += n_here;
        }

        if !info.has_strings {
            return Ok(ColumnData::F64(out));
        }

        let mut cells: Vec<CellValue> = out
            .iter()
            .map(|v| {
                if v.is_nan() {
                    CellValue::Null
                } else {
                    CellValue::Number(*v)
                }
            })
            .collect();
        let vocab = &info.string_vocab;
        let mut pos = 0usize;
        for seg in &info.segments {
            if let (Some(rows), Some(codes)) = (seg.str_rows, seg.str_codes) {
                let rows_raw = self.read_segment(rows)?;
                let codes_raw = self.read_segment(codes)?;
                for (r, c) in rows_raw.chunks_exact(4).zip(codes_raw.chunks_exact(2)) {
                    let row = i32::from_le_bytes([r[0], r[1], r[2], r[3]]) as usize;
                    let code = i16::from_le_bytes([c[0], c[1]]);
                    if code >= 0 {
                        if let Some(text) = vocab.get(code as usize) {
                            if pos + row < cells.len() {
                                cells[pos + row] = CellValue::Text(text.clone());
                            }
                        }
                    }
                }
            }
            pos += seg.values[1] as usize / item_size;
        }
        Ok(ColumnData::Mixed(cells))
    }

    pub fn column_stats(&self, index: usize) -> Result<SeriesStats, StorageError> {
        let col = self.read_column(index)?;
        Ok(compute_stats_for_column(&col))
    }

    pub fn row_results(&self) -> Result<Vec<Option<String>>, StorageError> {
        self.read_vocab_rows(
            &self.header.row_meta.result_segments,
            &self.header.row_meta.result_vocab,
        )
    }

    pub fn row_sites(&self) -> Result<Vec<Option<String>>, StorageError> {
        self.read_vocab_rows(
            &self.header.row_meta.site_segments,
            &self.header.row_meta.site_vocab,
        )
    }

    pub fn row_hard_bins(&self) -> Result<Vec<Option<String>>, StorageError> {
        self.read_vocab_rows(
            &self.header.row_meta.hard_bin_segments,
            &self.header.row_meta.hard_bin_vocab,
        )
    }

    pub fn row_soft_bins(&self) -> Result<Vec<Option<String>>, StorageError> {
        self.read_vocab_rows(
            &self.header.row_meta.soft_bin_segments,
            &self.header.row_meta.soft_bin_vocab,
        )
    }

    pub fn row_uuts(&self) -> Result<Vec<Option<i32>>, StorageError> {
        let mut out = vec![None; self.header.n_rows];
        let mut pos = 0usize;
        for seg in &self.header.row_meta.uut_segments {
            let raw = self.read_segment(*seg)?;
            for (i, c) in raw.chunks_exact(4).enumerate() {
                let v = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                if v != UUT_NULL && pos + i < out.len() {
                    out[pos + i] = Some(v);
                }
            }
            pos += raw.len() / 4;
        }
        Ok(out)
    }

    fn read_vocab_rows(
        &self,
        segments: &[[i64; 2]],
        vocab: &[String],
    ) -> Result<Vec<Option<String>>, StorageError> {
        let mut out = vec![None; self.header.n_rows];
        let mut pos = 0usize;
        for seg in segments {
            let raw = self.read_segment(*seg)?;
            for (i, c) in raw.chunks_exact(2).enumerate() {
                let code = i16::from_le_bytes([c[0], c[1]]);
                if code >= 0 {
                    if let Some(text) = vocab.get(code as usize) {
                        if pos + i < out.len() {
                            out[pos + i] = Some(text.clone());
                        }
                    }
                }
            }
            pos += raw.len() / 2;
        }
        Ok(out)
    }

    fn read_segment(&self, segment: [i64; 2]) -> Result<Vec<u8>, StorageError> {
        let [offset, len] = segment;
        if offset < 0 || len < 0 {
            return Err(StorageError::Corrupt("negative segment offset".into()));
        }
        let mut file = self
            .file
            .lock()
            .map_err(|_| StorageError::Codec("cache file lock poisoned".into()))?;
        file.seek(SeekFrom::Start(offset as u64))?;
        let mut buf = vec![0u8; len as usize];
        file.read_exact(&mut buf)?;
        Ok(buf)
    }
}

/// Read-only port used by analysis code. Keeping this trait separate from the
/// concrete FTCOL store leaves room for Parquet/Arrow adapters.
pub trait TableReader: Send + Sync {
    fn n_rows(&self) -> usize;
    fn n_items(&self) -> usize;
    fn item_numbers(&self) -> Vec<i64>;
    fn read_column(&self, index: usize) -> Result<ColumnData, StorageError>;
    fn column_stats(&self, index: usize) -> Result<SeriesStats, StorageError>;
}

impl TableReader for ColumnarStore {
    fn n_rows(&self) -> usize {
        self.n_rows()
    }

    fn n_items(&self) -> usize {
        self.n_items()
    }

    fn item_numbers(&self) -> Vec<i64> {
        self.item_numbers()
    }

    fn read_column(&self, index: usize) -> Result<ColumnData, StorageError> {
        self.read_column(index)
    }

    fn column_stats(&self, index: usize) -> Result<SeriesStats, StorageError> {
        self.column_stats(index)
    }
}
