import os
import sys
import errno
import shutil
import filecmp
from packaging.version import Version
from enum import Enum

from patcher.constants import COLOR_CYAN, MIN_ANTIGRAVITY_VERSION
from patcher.utils.console import (
    color,
    info,
    hint,
    ok,
    warn,
    err,
    step,
    print_panel,
)
from patcher.utils.file import (
    file_hash,
    file_size,
    format_bytes,
    fix_posix_permissions,
    resign_macos_bundle,
    resign_macos_binary,
    ensure_macos_writable,
)
from patcher.utils.update import handle_patch_failure
from patcher.utils.admin import terminate_processes
from patcher.utils.atomic import atomic_replace_posix, apply_patches_to_data
from patcher.utils.literal import (
    OLD,
    NEW,
    GATE,
    count_subslice,
    offsets_of,
    replace_subslice,
    get_status,
)

BAK_EXT = ".agybak"


class VersionStatus(Enum):
    OK = "ok"
    TOO_OLD = "too_old"
    NOT_FOUND = "not_found"
    PARSE_ERROR = "parse_error"


from patcher.manager.discovery import find_asar_relative_to_manager, read_package_json_from_asar


def check_antigravity_version(asar_path):
    ver_str = read_package_json_from_asar(asar_path)
    if ver_str is None:
        return VersionStatus.NOT_FOUND, None

    try:
        detected = Version(ver_str)
        minimum = Version(MIN_ANTIGRAVITY_VERSION)
        status = VersionStatus.OK if detected >= minimum else VersionStatus.TOO_OLD
        return status, ver_str
    except Exception:
        return VersionStatus.PARSE_ERROR, ver_str


def is_locked(path):
    """На POSIX замена через os.replace возможна при работающем процессе."""
    if os.name != "nt":
        return False
    try:
        with open(path, "r+b"):
            return False
    except OSError:
        return True


def is_already_patched(path):
    return get_status(path)[0] == "patched"


def _make_backup(path):
    """Снимок чистого файла как <path>.agybak (только pristine-билд)."""
    bak = path + BAK_EXT
    if os.path.exists(bak):
        if filecmp.cmp(path, bak, shallow=False):
            return
        info(f"Backup is stale (app updated) — refreshing {os.path.basename(path)}{BAK_EXT}")
    else:
        info(f"Creating backup -> {os.path.basename(path)}{BAK_EXT}")
    if sys.platform == "darwin":
        ensure_macos_writable(path)
    try:
        shutil.copy2(path, bak)
    except (PermissionError, OSError) as e:
        need_retry = (
            sys.platform == "darwin"
            and isinstance(e, OSError)
            and e.errno in (errno.EPERM, errno.EACCES)
        )
        if need_retry:
            warn("Backup blocked by macOS flags, retrying after removing flags...")
            ensure_macos_writable(path)
            shutil.copy2(path, bak)
        else:
            raise
    fix_posix_permissions(bak)
    ok(f"Backup: {os.path.basename(bak)} ({format_bytes(file_size(bak))})")


def do_patch_manager(path):
    if not path or not os.path.isfile(path):
        from patcher.cli import offer_download_and_block
        offer_download_and_block("Antigravity 2.0")
        return

    hash_before = file_hash(path)
    info(f"Target: {color(path, COLOR_CYAN)}")
    hint(f"Size: {color(format_bytes(file_size(path)), COLOR_CYAN)}")

    # Проверка версии Antigravity (считывается из package.json в app.asar)
    asar_path = find_asar_relative_to_manager(path)
    if asar_path:
        ver_status, ver_str = check_antigravity_version(asar_path)
        if ver_status == VersionStatus.TOO_OLD:
            err(f"Unsupported version: {ver_str}")
            err(f"Minimum required: {MIN_ANTIGRAVITY_VERSION}")
            hint("Please update Antigravity and try again.")
            from patcher.cli import confirmed
            if not confirmed("Proceed anyway?"):
                return
        elif ver_status == VersionStatus.NOT_FOUND:
            warn("Could not detect Antigravity version (package.json not found in ASAR).")
            from patcher.cli import confirmed
            if not confirmed("Proceed without version check?"):
                return
        elif ver_status == VersionStatus.PARSE_ERROR:
            warn(f"Could not parse version string: {ver_str}")
            from patcher.cli import confirmed
            if not confirmed("Proceed anyway?"):
                return
    print()

    write_success = False
    offsets = []
    for attempt in range(2):
        if is_locked(path):
            if attempt == 0:
                from patcher.cli import confirmed
                warn("Binary is locked (Antigravity Manager is running).")
                if confirmed("Would you like to automatically close running Antigravity processes and retry?"):
                    terminate_processes(["Antigravity", "Antigravity IDE", "antigravity", "antigravity-ide", "language_server"])
                    import time
                    time.sleep(1.5)
                    continue
            err("File is locked — close the app first.")
            return

        try:
            with open(path, "rb") as f:
                bdata = bytearray(f.read())
        except OSError as e:
            err(f"Read error: {e}")
            return

        n_old = count_subslice(bdata, OLD)
        n_new = count_subslice(bdata, NEW)
        if n_old == 0:
            if n_new > 0:
                hint("Antigravity Manager already patched (ineligible -> inexigible).")
                return
            err("ineligible literal not found — nothing to patch (unsupported version?)")
            handle_patch_failure()
            return

        offsets = offsets_of(bdata, OLD)

        if n_new == 0:
            try:
                _make_backup(path)
            except (PermissionError, OSError) as e:
                err(f"Backup error: {e}")
                if sys.platform == "darwin":
                    hint("macOS blocked writing inside Antigravity.app (Errno 1 Operation not permitted).")
                    hint("Close Antigravity, then re-run the patcher with sudo:")
                    hint("  sudo python main.py   (or sudo ./Open_AG_Patcher)")
                else:
                    hint("No write access — re-run as admin/root and close Antigravity first.")
                handle_patch_failure()
                return

        try:
            bdata = apply_patches_to_data(
                bdata, [(off, GATE) for off in offsets]
            )
            if os.name == "nt":
                with open(path, "r+b") as f:
                    f.seek(0)
                    f.write(bdata)
                    f.flush()
                    os.fsync(f.fileno())
            else:
                if sys.platform == "darwin":
                    ensure_macos_writable(path)
                atomic_replace_posix(path, bytes(bdata))
            write_success = True
            break
        except PermissionError as e:
            if attempt == 0:
                if sys.platform == "darwin":
                    warn(f"Write blocked by macOS (flags/owner): {e}")
                    ensure_macos_writable(path)
                    import time
                    time.sleep(0.5)
                    continue
                from patcher.cli import confirmed
                warn(f"Permission denied (file locked): {e}")
                if confirmed("Would you like to automatically close running processes and retry?"):
                    terminate_processes(["Antigravity", "Antigravity IDE", "antigravity", "antigravity-ide", "language_server"])
                    import time
                    time.sleep(1.5)
                    continue
            err(f"Write error (Permission denied): {e}")
            if sys.platform == "darwin":
                hint("Close Antigravity and re-run with sudo: sudo python main.py")
            handle_patch_failure()
            return
        except OSError as e:
            if e.errno in (errno.EPERM, errno.EACCES) and attempt == 0 and sys.platform == "darwin":
                warn(f"Write blocked by macOS (flags/owner): {e}")
                ensure_macos_writable(path)
                import time
                time.sleep(0.5)
                continue
            err(f"Write error: {e}")
            handle_patch_failure()
            return
        except Exception as e:
            err(f"Write error: {e}")
            handle_patch_failure()
            return

    if not write_success:
        handle_patch_failure()
        return

    hash_after = file_hash(path)
    resign_macos_bundle(path)
    resign_macos_binary(path)
    print()
    step("Patch manager binary", True, f"{len(offsets)} occurrence(s)")
    print()
    panel_rows = [
        ("Target", os.path.basename(path)),
        ("Patch", GATE.desc),
        ("Matches", str(len(offsets))),
    ]
    if hash_before and hash_after:
        panel_rows.append(("Before", f"{hash_before[:8]}...{hash_before[56:]}"))
        panel_rows.append(("After", f"{hash_after[:8]}...{hash_after[56:]}"))
    print_panel("PATCH COMPLETE", panel_rows)
    hint("Restart Antigravity/Antigravity IDE for the changes to take effect.")


def do_restore_manager(path):
    from patcher.cli import confirmed

    if not os.path.isfile(path):
        err(f"Target is not a file: {path}")
        return

    bak = path + BAK_EXT
    status, _ = get_status(path)
    if status != "patched":
        hint("Manager is already clean — revert not needed (downgrade protection).")
        return

    if is_locked(path):
        err("Binary is locked — close the app first.")
        return

    if not confirmed("Restore Manager from backup?"):
        hint("Restore cancelled.")
        return

    hash_before = file_hash(path)
    try:
        if os.path.exists(bak):
            if os.name == "nt":
                shutil.copy2(bak, path)
            else:
                with open(bak, "rb") as f:
                    bak_data = f.read()
                atomic_replace_posix(path, bak_data, meta_source=bak)
            fix_posix_permissions(path)
            source = "backup"
        else:
            with open(path, "rb") as f:
                data = bytearray(f.read())
            reverted = replace_subslice(data, NEW, OLD)
            if not reverted:
                err("Nothing to revert on place (inexigible literal not found).")
                return
            if os.name == "nt":
                with open(path, "r+b") as f:
                    f.seek(0)
                    f.write(data)
                    f.flush()
                    os.fsync(f.fileno())
            else:
                if sys.platform == "darwin":
                    ensure_macos_writable(path)
                atomic_replace_posix(path, bytes(data))
            fix_posix_permissions(path)
            source = f"in-place ({reverted} occurrence(s))"
    except Exception as e:
        err(f"Restore error: {e}")
        return

    hash_after = file_hash(path)
    resign_macos_bundle(path)
    resign_macos_binary(path)
    print()
    panel_rows = [("Target", os.path.basename(path)), ("Source", source)]
    if hash_before and hash_after and hash_before != hash_after:
        panel_rows.append(("Before", f"{hash_before[:8]}...{hash_before[56:]}"))
        panel_rows.append(("After", f"{hash_after[:8]}...{hash_after[56:]}"))
    print_panel("RESTORE COMPLETE", panel_rows)
