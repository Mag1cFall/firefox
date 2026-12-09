/* Copyright 2018 Mozilla Foundation
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
extern crate encoding_c;
extern crate encoding_c_mem;
extern crate encoding_rs;
extern crate mozglue_static;
extern crate normalizer_glue;
extern crate zlib_rs;

#[cfg(feature = "gluesmith")]
extern crate gluesmith;

#[cfg(feature = "icu4x")]
extern crate icu_capi;

#[cfg(feature = "icu4x")]
extern crate properties_glue;

#[cfg(feature = "icu4x")]
extern crate unicode_bidi_ffi;

#[cfg(feature = "icu4x")]
extern crate collator_glue;

#[cfg(feature = "icu4x")]
extern crate locale_glue;

/// mz_gzip_bound 返回 mz_gzip 压缩 len 字节时输出缓冲区所需的字节数上限
#[no_mangle]
pub extern "C" fn mz_gzip_bound(len: usize) -> usize {
    zlib_rs::compress_bound(len) + 32
}

/// mz_gzip 按 Firefox CompressionStream("gzip") 的参数与调用顺序以 zlib-rs 压缩 input，返回写入 out 的字节数，失败时为 0
#[no_mangle]
pub unsafe extern "C" fn mz_gzip(input: *const u8, len: usize, out: *mut u8, cap: usize) -> usize {
    use zlib_rs::c_api::z_stream;
    use zlib_rs::deflate::{self, DeflateConfig, DeflateStream, Method, Strategy};
    use zlib_rs::{DeflateFlush, ReturnCode};
    let mut stream: z_stream = std::mem::zeroed();
    let config = DeflateConfig { level: -1, method: Method::Deflated, window_bits: 31, mem_level: 8, strategy: Strategy::Default };
    if deflate::init(&mut stream, config) != ReturnCode::Ok {
        return 0;
    }
    stream.next_in = input as *mut u8;
    stream.avail_in = len as _;
    stream.next_out = out;
    stream.avail_out = cap as _;
    let code = match DeflateStream::from_stream_mut(&mut stream) {
        Some(state) => {
            deflate::deflate(state, DeflateFlush::NoFlush);
            deflate::deflate(state, DeflateFlush::Finish)
        }
        None => ReturnCode::StreamError,
    };
    let written = stream.total_out as usize;
    if let Some(state) = DeflateStream::from_stream_mut(&mut stream) {
        let _ = deflate::end(state);
    }
    if code == ReturnCode::StreamEnd { written } else { 0 }
}

/// mz_encoding_name 按 WHATWG Encoding 标准把 label 规范为小写编码名写入 out，不支持或 replacement 时返回 0
#[no_mangle]
pub unsafe extern "C" fn mz_encoding_name(
    label: *const u8,
    label_len: usize,
    out: *mut u8,
    cap: usize,
) -> usize {
    let bytes = if label_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(label, label_len)
    };
    let Some(enc) = encoding_rs::Encoding::for_label_no_replacement(bytes) else {
        return 0;
    };
    let name = enc.name().as_bytes();
    if name.len() > cap {
        return 0;
    }
    let dst = std::slice::from_raw_parts_mut(out, name.len());
    for (d, &s) in dst.iter_mut().zip(name.iter()) {
        *d = s.to_ascii_lowercase();
    }
    name.len()
}

/// mz_decode_text_bound 返回以 name 编码解码 input_len 字节所需的 UTF-8 输出缓冲区上限，未知编码返回 0
#[no_mangle]
pub unsafe extern "C" fn mz_decode_text_bound(
    name: *const u8,
    name_len: usize,
    input_len: usize,
) -> usize {
    let bytes = if name_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(name, name_len)
    };
    let Some(enc) = encoding_rs::Encoding::for_label_no_replacement(bytes) else {
        return 0;
    };
    enc.new_decoder_without_bom_handling()
        .max_utf8_buffer_length(input_len)
        .unwrap_or(0)
}

/// mz_decode_text 按 WHATWG 编码解码 input 为 UTF-8 写入 out（不剥离 BOM），返回写入字节数；编码无效或 fatal 遇到非法序列返回 -1，缓冲区不足返回 -2
#[no_mangle]
pub unsafe extern "C" fn mz_decode_text(
    name: *const u8,
    name_len: usize,
    input: *const u8,
    input_len: usize,
    fatal: bool,
    out: *mut u8,
    cap: usize,
) -> isize {
    let name_bytes = if name_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(name, name_len)
    };
    let Some(enc) = encoding_rs::Encoding::for_label_no_replacement(name_bytes) else {
        return -1;
    };
    let src = if input_len == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(input, input_len)
    };
    let dst = if cap == 0 {
        &mut [][..]
    } else {
        std::slice::from_raw_parts_mut(out, cap)
    };
    let mut decoder = enc.new_decoder_without_bom_handling();
    if fatal {
        let (result, _, written) = decoder.decode_to_utf8_without_replacement(src, dst, true);
        match result {
            encoding_rs::DecoderResult::InputEmpty => written as isize,
            encoding_rs::DecoderResult::OutputFull => -2,
            encoding_rs::DecoderResult::Malformed(_, _) => -1,
        }
    } else {
        let (result, _, written, _) = decoder.decode_to_utf8(src, dst, true);
        match result {
            encoding_rs::CoderResult::InputEmpty => written as isize,
            encoding_rs::CoderResult::OutputFull => -2,
        }
    }
}
