# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at http://mozilla.org/MPL/2.0/.

import hashlib
import lzma
import os


def main(output, data_file, template):
    with open(data_file, "rb") as f:
        raw = f.read()
    digest = hashlib.sha256(raw).hexdigest()
    xz_data = lzma.compress(raw, format=lzma.FORMAT_XZ, check=lzma.CHECK_CRC32, preset=6)
    xz_path = os.path.join(os.path.dirname(os.path.abspath(output.name)), "icudt78l.dat.xz")
    if not os.path.exists(xz_path) or open(xz_path, "rb").read() != xz_data:
        with open(xz_path, "wb") as xf:
            xf.write(xz_data)
    xz_inc = xz_path.replace("\\", "/")
    output.write(f'#define ICU_DATA_HASH "{digest}"\n')
    output.write(f'#define ICU_DATA_XZ_FILE "{xz_inc}"\n')
    output.write(f"#define ICU_DATA_XZ_SIZE {len(xz_data)}\n")
    output.write(f"#define ICU_DATA_RAW_SIZE {len(raw)}\n")
    with open(template) as f:
        output.write(f.read())
