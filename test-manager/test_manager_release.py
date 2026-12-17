#!/usr/bin/env python3
"""Совместимость бинарного патча `ineligible` -> `inexigible` с последним
релизом Antigravity App (`language_server`).

Скачивает архив Antigravity App с https://antigravity.google/download
(или берёт его из кэша / локального файла), находит `language_server`, и проверяет:
  1. свежий бинарник содержит литерал `ineligible` (unpatched);
  2. патч применяется без изменения размера файла и детектируется как patched;
  3. повторное применение ничего не меняет (идемпотентность);
  4. версия из `app.asar` читается discovery-модулем;
  5. логика патча работает на синтетических байтах (без сети).

Метод перенесён из ag-unblock-rs: архитектурные machine-code гейты
hasValidAuth=true (x64/ARM64) больше не используются — патч заменяет
10-байтовый литерал в protobuf-строке и работает на любой архитектуре.

Только стандартная библиотека Python (плюс сам патчер из source/).

Запуск из корня репозитория:
    python test-manager/test_manager_release.py
    python -m unittest discover -s test-manager -v

Переменные окружения:
    AG_MANAGER_ARCHIVE  - готовый архив/бинарь на диске (без скачивания)
    AG_MANAGER_URL      - прямой URL архива вместо страницы загрузки
    AG_MANAGER_VERSION  - ожидаемая версия (например 2.40.0)
    AG_MANAGER_PLATFORM - платформа со страницы загрузки (по умолчанию linux-x64)
    AG_MANAGER_CACHE    - каталог кэша архивов между запусками
"""
import hashlib
import os
import re
import shutil
import sys
import tarfile
import tempfile
import unittest
import urllib.parse
import urllib.request

DOWNLOAD_PAGE = "https://antigravity.google/download/"
USER_AGENT = "open-antigravity-patcher-compat-test"

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "source"))

from patcher.utils import literal as lit  # noqa: E402
from patcher.manager import patcher as mp  # noqa: E402
from patcher.manager import discovery as mdisc  # noqa: E402
from patcher.utils.atomic import apply_patches_to_data  # noqa: E402


def _find_links(html, platform_attr, url_marker):
    """Собрать URL загрузок со страницы: атрибут платформы -> URL."""
    links = {}
    for tag in re.findall(r"<a\b[^>]*>", html):
        m_url = re.search(r'href="([^"]+)"', tag)
        m_plat = re.search(r'%s="([^"]+)"' % platform_attr, tag)
        if m_url and m_plat and url_marker in m_url.group(1):
            links[m_plat.group(1)] = m_url.group(1)
    return links


def _fetch_archive_url(platform):
    req = urllib.request.Request(DOWNLOAD_PAGE, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        html = resp.read().decode("utf-8", "replace")
    links = _find_links(html, "data-hub-platform", "/antigravity-hub/")
    if platform not in links:
        raise LookupError("platform %r not on download page (have: %s)"
                          % (platform, ", ".join(sorted(links))))
    return links[platform]


def _check_version(url, expected):
    if not expected:
        return
    m = re.search(r"/antigravity-hub/([0-9][0-9.]*)-", url)
    found = m.group(1) if m else "unknown"
    if found != expected:
        raise ValueError("download page offers App %s, requested %s; "
                         "set AG_MANAGER_URL to an explicit archive URL" % (found, expected))


def _cache_path(workdir, url):
    name = urllib.parse.unquote(urllib.parse.urlsplit(url).path).split("/")[-1] or "app.archive"
    m = re.search(r"/antigravity-hub/([^/]+)/", url)
    token = m.group(1) if m else hashlib.sha1(url.encode("utf-8")).hexdigest()[:12]
    url_hash = hashlib.sha256(url.encode("utf-8")).hexdigest()[:12]
    return os.path.join(workdir, "%s-%s-%s" % (token.replace("/", "_"), url_hash, name))


def _download(url, dest):
    for _ in range(3):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            with urllib.request.urlopen(req, timeout=120) as resp, open(dest + ".part", "wb") as f:
                shutil.copyfileobj(resp, f, length=1024 * 1024)
            os.replace(dest + ".part", dest)
            return
        except Exception:
            try:
                os.unlink(dest + ".part")
            except OSError:
                pass
    raise IOError("failed to download %s" % url)


def _read_archive(archive):
    """Достать language_server и app.asar из архива (или прочитать бинарь напрямую)."""
    if os.path.basename(archive).lower().startswith("language_server"):
        with open(archive, "rb") as f:
            return f.read(), archive, None, None
    with tarfile.open(archive, "r:*") as tf:
        binaries, asars = [], []
        for m in tf.getmembers():
            if not m.isfile():
                continue
            name = m.name.replace("\\", "/")
            base = os.path.basename(name)
            if base in ("language_server", "language_server.exe"):
                binaries.append((name, m))
            elif base in ("app.asar", "app1.asar"):
                asars.append((name, m))
        if not binaries:
            raise ValueError("archive has no language_server binary")
        chosen = next((b for b in binaries if "/bin/" in b[0]), binaries[0])
        data = tf.extractfile(chosen[1]).read()
        asar_data = tf.extractfile(asars[0][1]).read() if asars else None
        return data, chosen[0], asar_data, asars[0][0] if asars else None


def _write_temp(workdir, prefix, data):
    fd, path = tempfile.mkstemp(prefix=prefix, dir=workdir)
    with os.fdopen(fd, "wb") as f:
        f.write(data)
    return path


class LiteralPatchTests(unittest.TestCase):
    """Логика патча проверяется в памяти (без сети)."""

    def test_count_offsets_and_replace(self):
        original = b"xxineligibleyyineligiblezz"
        self.assertEqual(lit.count_subslice(original, lit.OLD), 2)
        self.assertEqual(lit.offsets_of(original), [2, 14])
        data = bytearray(original)
        self.assertEqual(lit.replace_subslice(data), 2)
        self.assertEqual(bytes(data), b"xxinexigibleyyinexigiblezz")
        self.assertEqual(len(data), len(original))

    def test_status_detection(self):
        self.assertEqual(lit.status_of_data(b"ineligible"), "unpatched")
        self.assertEqual(lit.status_of_data(b"inexigible"), "patched")
        self.assertEqual(lit.status_of_data(b"no literal"), "unknown")
        self.assertEqual(lit.status_of_data(b"ineligibleinexigible"), "unpatched")

    def test_revert_is_byte_exact(self):
        original = b"prefix ineligible suffix"
        patched = bytearray(original)
        lit.replace_subslice(patched)
        lit.replace_subslice(patched, lit.NEW, lit.OLD)
        self.assertEqual(bytes(patched), original)

    def test_gate_validated_write(self):
        original = bytearray(b"..ineligible..")
        out = apply_patches_to_data(bytearray(original), [(2, lit.GATE)])
        self.assertEqual(bytes(out), b"..inexigible..")
        self.assertEqual(len(out), len(original))
        with self.assertRaises(ValueError):
            apply_patches_to_data(bytearray(original), [(4, lit.GATE)])

    def test_architecture_independence(self):
        """Один и тот же литерал патчится в любом байтовом окружении."""
        for blob in (b"\x48\x85\xc0" + lit.OLD + b"\x90",
                     b"\x03\x20\x40\x39" + lit.OLD + b"\x1f\x20\x03\xd6"):
            fd, path = tempfile.mkstemp(prefix="lit-")
            try:
                with os.fdopen(fd, "wb") as f:
                    f.write(blob)
                self.assertEqual(mp.get_status(path)[0], "unpatched")
            finally:
                os.unlink(path)
            data = bytearray(blob)
            lit.replace_subslice(data)
            self.assertEqual(lit.status_of_data(data), "patched")
            self.assertEqual(len(data), len(blob))


class ManagerReleaseTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cache_dir = os.environ.get("AG_MANAGER_CACHE")
        if cache_dir:
            os.makedirs(cache_dir, exist_ok=True)
            cls.workdir = cache_dir
            cls._cleanup = False
        else:
            cls.workdir = tempfile.mkdtemp(prefix="manager-release-test-")
            cls._cleanup = True

        cls.extra_files = []
        local = os.environ.get("AG_MANAGER_ARCHIVE")
        if local:
            cls.archive = os.path.abspath(os.path.expanduser(local))
            if not os.path.isfile(cls.archive):
                raise unittest.SkipTest("AG_MANAGER_ARCHIVE does not exist: %s" % cls.archive)
            print("\nManager archive (local): %s" % cls.archive)
        else:
            platform = os.environ.get("AG_MANAGER_PLATFORM") or "linux-x64"
            try:
                url = os.environ.get("AG_MANAGER_URL") or _fetch_archive_url(platform)
                _check_version(url, os.environ.get("AG_MANAGER_VERSION"))
            except Exception as e:
                raise unittest.SkipTest("no access to Antigravity download page: %s" % e)
            cls.archive = _cache_path(cls.workdir, url)
            if not os.path.isfile(cls.archive) or os.path.getsize(cls.archive) < 1000:
                try:
                    _download(url, cls.archive)
                except Exception as e:
                    raise unittest.SkipTest("could not download App archive: %s" % e)
            print("\nApp archive: %s (%d bytes, %s)"
                  % (url, os.path.getsize(cls.archive), platform))

        try:
            cls.original, cls.binary_name, cls.asar_data, cls.asar_name = _read_archive(cls.archive)
        except Exception as e:
            raise unittest.SkipTest("could not read language_server from archive: %s" % e)
        cls.bin_path = _write_temp(cls.workdir, "language_server-", cls.original)
        cls.extra_files.append(cls.bin_path)
        print("Manager binary: %s (%d bytes)" % (cls.binary_name, len(cls.original)))

    @classmethod
    def tearDownClass(cls):
        if getattr(cls, "_cleanup", False):
            shutil.rmtree(cls.workdir, ignore_errors=True)
        elif getattr(cls, "extra_files", None):
            for path in cls.extra_files:
                try:
                    os.unlink(path)
                except OSError:
                    pass
        super().tearDownClass()

    def test_literal_detected_in_fresh_binary(self):
        status, gate = mp.get_status(self.bin_path)
        self.assertEqual(status, "unpatched",
                         "fresh language_server is not recognized as unpatched")
        self.assertIsNotNone(gate, "no gate returned")
        self.assertGreaterEqual(lit.count_subslice(self.original, lit.OLD), 1,
                                "ineligible literal not found in fresh language_server")

    def test_patch_detected_and_idempotent(self):
        offsets = lit.offsets_of(self.original)
        self.assertTrue(offsets, "no literals found in fresh language_server")
        data = apply_patches_to_data(
            bytearray(self.original), [(off, lit.GATE) for off in offsets]
        )
        self.assertEqual(len(data), len(self.original), "patch changed file size")

        patched_path = _write_temp(self.workdir, "language_server-patched-", bytes(data))
        self.extra_files.append(patched_path)
        self.assertEqual(mp.get_status(patched_path)[0], "patched",
                         "patched language_server not detected")

        # Повторное применение: в пропатченном файле не осталось OLD-литералов,
        # поэтому список смещений пуст и данные не меняются.
        again_offsets = lit.offsets_of(data)
        self.assertEqual(again_offsets, [], "unpatched literals survived")
        again = apply_patches_to_data(
            bytearray(data), [(off, lit.GATE) for off in again_offsets]
        )
        self.assertEqual(bytes(again), bytes(data), "patch is not idempotent")
        self.assertNotEqual(bytes(data), self.original, "patch produced no changes")

    def test_revert_is_byte_exact(self):
        offsets = lit.offsets_of(self.original)
        data = bytearray(self.original)
        apply_patches_to_data(data, [(off, lit.GATE) for off in offsets])
        lit.replace_subslice(data, lit.NEW, lit.OLD)
        self.assertEqual(bytes(data), self.original)

    def test_asar_version_and_discovery(self):
        if not self.asar_data:
            self.skipTest("archive has no app.asar")
        asar_path = _write_temp(self.workdir, "app-", self.asar_data)
        self.extra_files.append(asar_path)
        version = mdisc.read_package_json_from_asar(asar_path)
        self.assertTrue(version, "no version in app.asar")
        status, detected = mp.check_antigravity_version(asar_path)
        self.assertEqual(detected, version)
        self.assertNotEqual(status, mp.VersionStatus.TOO_OLD,
                            "fresh App is older than MIN_ANTIGRAVITY_VERSION")

        root = tempfile.mkdtemp(prefix="manager-layout-")
        try:
            bindir = os.path.join(root, "resources", "bin")
            os.makedirs(bindir)
            shutil.copyfile(self.bin_path, os.path.join(bindir, "language_server"))
            shutil.copyfile(asar_path, os.path.join(root, "resources", "app.asar"))
            self.assertEqual(
                mdisc.find_asar_relative_to_manager(os.path.join(bindir, "language_server")),
                os.path.join(root, "resources", "app.asar"))
        finally:
            shutil.rmtree(root, ignore_errors=True)


class ArchiveCacheTests(unittest.TestCase):
    def test_architectures_have_distinct_cache_paths(self):
        base = "https://example.com/antigravity-hub/2.40.0-build/"
        x64 = _cache_path("cache", base + "linux-x64/Antigravity.tar.gz")
        arm64 = _cache_path("cache", base + "linux-arm/Antigravity.tar.gz")
        self.assertNotEqual(x64, arm64)


if __name__ == "__main__":
    unittest.main(verbosity=2)
