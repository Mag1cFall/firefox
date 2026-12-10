/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <mutex>

extern "C" {
#include "xz.h"
extern const uint8_t icudt78_xz_dat[];
extern const uint64_t icudt78_xz_size;
extern const uint64_t icudt78_raw_size;
}

extern "C" const void* mozilla_intl_get_icudata(size_t* out_size) {
  static std::once_flag once;
  static void* aligned_buf = nullptr;
  static size_t decoded_len = 0;

  std::call_once(once, []() {
    size_t raw_size = static_cast<size_t>(icudt78_raw_size);
    size_t xz_size = static_cast<size_t>(icudt78_xz_size);
    if (raw_size == 0 || xz_size == 0) {
      return;
    }
    uint8_t* storage = static_cast<uint8_t*>(std::malloc(raw_size + 16));
    if (!storage) {
      return;
    }
    uintptr_t addr = reinterpret_cast<uintptr_t>(storage);
    uint8_t* out = reinterpret_cast<uint8_t*>((addr + 15) & ~uintptr_t(15));

    xz_crc32_init();
    struct xz_dec* dec = xz_dec_init(XZ_SINGLE, 0);
    if (!dec) {
      std::free(storage);
      return;
    }
    struct xz_buf b;
    b.in = icudt78_xz_dat;
    b.in_pos = 0;
    b.in_size = xz_size;
    b.out = out;
    b.out_pos = 0;
    b.out_size = raw_size;
    enum xz_ret ret = xz_dec_run(dec, &b);
    xz_dec_end(dec);
    if (ret != XZ_STREAM_END || b.out_pos != raw_size) {
      std::free(storage);
      return;
    }
    aligned_buf = out;
    decoded_len = raw_size;
  });

  if (out_size) {
    *out_size = decoded_len;
  }
  return aligned_buf;
}
