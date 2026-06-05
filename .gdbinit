
# 1. Allow GDB to load scripts from the Nix store
add-auto-load-safe-path /

# 2. Dynamically load Rust pretty printers
python
import os
import subprocess
try:
    sysroot = subprocess.check_output(['rustc', '--print', 'sysroot']).decode('utf-8').strip()
    rust_etc = os.path.join(sysroot, 'lib/rustlib/etc')
    if os.path.exists(rust_etc):
        import sys
        sys.path.insert(0, rust_etc)
        gdb.execute(f'source {os.path.join(rust_etc, "gdb_load_rust_pretty_printers.py")}')
except Exception as e:
    print(f"Failed to load Rust pretty printers: {e}")
end
