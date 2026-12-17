import os
import sys
import errno
import shutil
import filecmp

from patcher.constants import COLOR_CYAN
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
    ALL_GATES,
    count_subslice,
    offsets_of,
    replace_subslice,
    get_status,
)

BAK_EXT = ".agybak"


def is_locked(path):
    """
    True, если файл занят (приложение запущено).

    На POSIX замена файла через os.replace возможна даже при работающем процессе,
    поэтому блокирующим считаем только Windows.
    """
    if os.name != "nt":
        return False
    try:
        with open(path, "r+b"):
            return False
    except OSError:
        return True


def is_already_patched(path):
    """True только если все вхождения литерала заменены."""
    return get_status(path)[0] == "patched"


def _make_backup(path):
    """Снимок чистого файла как <path>.agybak.

    Вызывается только когда файл pristine (NEW не встречается) — живые байты
    это оригинал. Бэкап, не совпадающий с файлом, устарел (приложение
    автообновилось) — обновляем его, а не храним старый билд.
    """
    bak = path + BAK_EXT
    if os.path.exists(bak):
        if filecmp.cmp(path, bak, shallow=False):
            return  # бэкап уже соответствует этому билду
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


def _copy_to_user_bin(path):
    from patcher.utils.file import get_posix_invoking_user_home
    user_home = get_posix_invoking_user_home()
    dest_dir = os.path.join(user_home, ".local", "bin") if user_home else os.path.expanduser("~/.local/bin")
    dest_path = os.path.join(dest_dir, "agy")
    if os.path.abspath(path) == os.path.abspath(dest_path):
        return
    info(f"Storing file in user system folder -> {dest_path}")
    try:
        os.makedirs(dest_dir, exist_ok=True)
        if os.path.exists(dest_path):
            try:
                os.remove(dest_path)
            except Exception:
                pass
        shutil.copy2(path, dest_path)
        os.chmod(dest_path, 0o755)
        ok(f"File successfully copied to: {dest_path}")
    except Exception as e:
        warn(f"Could not copy file to {dest_path}: {e}")


def do_patch_agy(path):
    if not path or not os.path.isfile(path):
        from patcher.cli import offer_download_and_block
        offer_download_and_block("Antigravity CLI")
        return

    hash_before = file_hash(path)
    info(f"Target: {color(path, COLOR_CYAN)}")
    hint(f"Size: {color(format_bytes(file_size(path)), COLOR_CYAN)}")
    print()

    write_success = False
    offsets = []
    for attempt in range(2):
        if is_locked(path):
            if attempt == 0:
                from patcher.cli import confirmed
                warn("Binary is locked (Antigravity CLI is running).")
                if confirmed("Would you like to automatically close running agy processes and retry?"):
                    from patcher.utils.admin import terminate_processes as _terminate
                    _terminate(["agy"])
                    import time
                    time.sleep(1.5)
                    continue
            err("File is locked — close Antigravity CLI first.")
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
                hint("agy already patched (ineligible -> inexigible).")
                return
            err("ineligible literal not found — nothing to patch (unsupported version?)")
            handle_patch_failure()
            return

        offsets = offsets_of(bdata, OLD)

        # Бэкап обновляем только из 100% чистого файла, чтобы не затереть оригинал.
        if n_new == 0:
            try:
                _make_backup(path)
            except (PermissionError, OSError) as e:
                err(f"Backup error: {e}")
                if sys.platform == "darwin":
                    hint("macOS blocked writing (Errno 1 Operation not permitted).")
                    hint("Close Antigravity, then re-run the patcher with sudo:")
                    hint("  sudo python main.py   (or sudo ./Open_AG_Patcher)")
                else:
                    hint("No write access — re-run as admin/root and close agy first.")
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
                if confirmed("Would you like to automatically close running agy processes and retry?"):
                    from patcher.utils.admin import terminate_processes as _terminate
                    _terminate(["agy"])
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
    if os.name == "posix":
        _copy_to_user_bin(path)
    print()
    step("Patch agy binary", True, f"{len(offsets)} occurrence(s)")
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
    hint("Restart Antigravity CLI for the change to take effect.")


def do_restore_agy(path):
    from patcher.cli import confirmed

    if not os.path.isfile(path):
        err(f"Target is not a file: {path}")
        return

    bak = path + BAK_EXT
    status, _ = get_status(path)
    if status != "patched":
        # Защита от даунгрейда: файл уже чистый (например, после обновления).
        hint("agy is already clean — revert not needed (downgrade protection).")
        return

    if is_locked(path):
        err("Binary is locked — close Antigravity CLI first.")
        return

    if not confirmed("Restore agy from backup?"):
        hint("Restore cancelled.")
        return

    hash_before = file_hash(path)
    try:
        if os.path.exists(bak):
            # Резервная копия — точный оригинальный билд.
            if os.name == "nt":
                shutil.copy2(bak, path)
            else:
                with open(bak, "rb") as f:
                    bak_data = f.read()
                atomic_replace_posix(path, bak_data, meta_source=bak)
            fix_posix_permissions(path)
            source = "backup"
        else:
            # Откат на месте: замена побайтово обратима без бэкапа
            # (New и Old одинаковой длины, смещения не сдвигаются).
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
    if os.name == "posix":
        _copy_to_user_bin(path)
    print()
    panel_rows = [("Target", os.path.basename(path)), ("Source", source)]
    if hash_before and hash_after and hash_before != hash_after:
        panel_rows.append(("Before", f"{hash_before[:8]}...{hash_before[56:]}"))
        panel_rows.append(("After", f"{hash_after[:8]}...{hash_after[56:]}"))
    print_panel("RESTORE COMPLETE", panel_rows)
