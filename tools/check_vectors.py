#!/usr/bin/env python3
"""The vectors job: every generator in tools/vectors.toml with --check.

    python3 tools/check_vectors.py               every generator with --check
    python3 tools/check_vectors.py --claims-only only that every folder under
                                                 spikes/vectors/ is claimed
    python3 tools/check_vectors.py --cer DIR     also run the checks against a
                                                 CER checkout at the pinned
                                                 commit

It fails on a folder under spikes/vectors/ that no generator claims, and on
any generator whose --check fails (tools/ref/manifest.py).
"""

import sys

from ref import manifest

if __name__ == "__main__":
    sys.exit(manifest.main(sys.argv[1:]))
