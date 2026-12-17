#!/usr/bin/env python3
"""Совместимость IDE-патча с последним релизом Antigravity IDE (Standalone).

Скачивает архив с https://antigravity.google/download (или берёт его из кэша /
из локального файла), находит `main.js`, и проверяет:
  1. сигнатура `isGoogleInternal` находится в свежей сборке;
  2. патч применяется (оригинал сохраняется в комментарии ag-unblock) и
     детектируется как `is_already_patched()`;
  3. повторное применение ничего не меняет (идемпотентность);
  4. откат на месте без бэкапа возвращает исходное содержимое;
  5. если доступен node — пропатченный JS синтаксически корректен.

Формат патча перенесён из ag-unblock-rs: `resetIsTierGCPTos(),true/*ag-unblock:
<оригинальное выражение>*/)` вместо простого `resetIsTierGCPTos(),true`.

Только стандартная библиотека Python (плюс сам патчер из source/).

Запуск из корня репозитория:
    python test-ide/test_ide_release.py
    python -m unittest discover -s test-ide -v

Переменные окружения:
    AG_IDE_ARCHIVE  - готовый архив/файл main.js на диске (без скачивания)
    AG_IDE_URL      - прямой URL архива вместо страницы загрузки
    AG_IDE_VERSION  - ожидаемая версия (например 2.10.0)
    AG_IDE_PLATFORM - платформа со страницы загрузки (по умолчанию linux-x64)
    AG_IDE_CACHE    - каталог кэша архивов между запусками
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

from patcher.ide import patcher as ip  # noqa: E402
from patcher.ide import discovery as idisc  # noqa: E402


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
    links = _find_links(html, "data-ide-platform", "/antigravity/stable/")
    if platform not in links:
        raise LookupError("platform %r not on download page (have: %s)"
                          % (platform, ", ".join(sorted(links))))
    return links[platform]


def _check_version(url, expected):
    if not expected:
        return
    m = re.search(r"/stable/([0-9][0-9.]*)-", url)
    found = m.group(1) if m else "unknown"
    if found != expected:
        raise ValueError("download page offers IDE %s, requested %s; "
                         "set AG_IDE_URL to an explicit archive URL" % (found, expected))


def _cache_path(workdir, url):
    name = urllib.parse.unquote(urllib.parse.urlsplit(url).path).split("/")[-1] or "ide.archive"
    m = re.search(r"/stable/([^/]+)/", url)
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


def _read_main_js(archive):
    """Достать main.js из tar.gz (или прочитать напрямую, если передали файл)."""
    if archive.lower().endswith((".js", ".mjs")):
        with open(archive, "r", encoding="utf-8") as f:
            return f.read(), archive
    with tarfile.open(archive, "r:*") as tf:
        members = [m for m in tf.getmembers()
                   if m.isfile() and os.path.basename(m.name) == "main.js"]
        if not members:
            raise ValueError("archive has no main.js")
        preferred = ("resources/app/out/main.js", "resources/app/main.js", "out/main.js")
        chosen = None
        for suffix in preferred:
            for m in members:
                if m.name.replace("\\", "/").endswith(suffix):
                    chosen = m
                    break
            if chosen:
                break
        if chosen is None:
            chosen = members[0]
        data = tf.extractfile(chosen).read()
    return data.decode("utf-8"), chosen.name


class IdeReleaseTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cache_dir = os.environ.get("AG_IDE_CACHE")
        if cache_dir:
            os.makedirs(cache_dir, exist_ok=True)
            cls.workdir = cache_dir
            cls._cleanup = False
        else:
            cls.workdir = tempfile.mkdtemp(prefix="ide-release-test-")
            cls._cleanup = True

        local = os.environ.get("AG_IDE_ARCHIVE")
        if local:
            cls.archive = os.path.abspath(os.path.expanduser(local))
            if not os.path.isfile(cls.archive):
                raise unittest.SkipTest("AG_IDE_ARCHIVE does not exist: %s" % cls.archive)
            print("\nIDE archive (local): %s" % cls.archive)
        else:
            platform = os.environ.get("AG_IDE_PLATFORM") or "linux-x64"
            try:
                url = os.environ.get("AG_IDE_URL") or _fetch_archive_url(platform)
                _check_version(url, os.environ.get("AG_IDE_VERSION"))
            except Exception as e:
                raise unittest.SkipTest("no access to Antigravity download page: %s" % e)
            cls.archive = _cache_path(cls.workdir, url)
            if not os.path.isfile(cls.archive) or os.path.getsize(cls.archive) < 1000:
                try:
                    _download(url, cls.archive)
                except Exception as e:
                    raise unittest.SkipTest("could not download IDE archive: %s" % e)
            print("\nIDE archive: %s (%d bytes, %s)"
                  % (url, os.path.getsize(cls.archive), platform))

        try:
            cls.original, cls.main_js = _read_main_js(cls.archive)
        except Exception as e:
            raise unittest.SkipTest("could not read main.js from archive: %s" % e)

    @classmethod
    def tearDownClass(cls):
        if getattr(cls, "_cleanup", False):
            shutil.rmtree(cls.workdir, ignore_errors=True)
        super().tearDownClass()

    def test_unpatched_signature_found(self):
        """Свежая сборка должна содержать проверку isGoogleInternal."""
        matches = ip.IDE_RE.findall(self.original)
        self.assertGreaterEqual(len(matches), 1,
                                "IDE_RE not found in fresh main.js (unsupported version?)")
        self.assertFalse(ip.is_already_patched(self.original),
                         "fresh main.js is already patched")

    def test_patch_detected_and_idempotent(self):
        patched, results = ip.apply_patches(self.original)
        self.assertTrue(results[0]["Applied"], "patch was not applied: %s" % results)
        self.assertNotEqual(patched, self.original, "patch produced no changes")
        self.assertEqual(len(ip.IDE_RE.findall(patched)), 0, "unpatched gate survived")
        self.assertIn(ip.JS_PATCH_PREFIX, patched)
        self.assertTrue(ip.is_already_patched(patched), "patched main.js not detected")

        again, again_results = ip.apply_patches(patched)
        self.assertEqual(again, patched, "patch is not idempotent")
        self.assertTrue(again_results[0]["Applied"])

        # Откат на месте без бэкапа должен вернуть исходный файл байт-в-байт.
        expected = len(ip.IDE_RE.findall(self.original))
        reverted, n = ip.revert_in_place(patched)
        self.assertEqual(n, expected, "revert did not restore all gates")
        self.assertEqual(reverted, self.original, "in-place revert is not byte-exact")

    @unittest.skipUnless(shutil.which("node"), "node is not installed")
    def test_patched_js_syntax(self):
        import subprocess

        patched, _results = ip.apply_patches(self.original)
        fd, path = tempfile.mkstemp(prefix="main-patched-", suffix=".js")
        try:
            with os.fdopen(fd, "w", encoding="utf-8", newline="") as f:
                f.write(patched)
            result = subprocess.run(["node", "--check", path], capture_output=True, text=True)
            self.assertEqual(result.returncode, 0,
                             "node --check failed: %s" % result.stderr[:1000])
        finally:
            if os.path.exists(path):
                os.unlink(path)

    def test_discovery_finds_main_js(self):
        """Поиск main.js по структуре каталогов Antigravity IDE."""
        root = tempfile.mkdtemp(prefix="ide-layout-")
        try:
            target = os.path.join(root, "resources", "app", "out", "main.js")
            os.makedirs(os.path.dirname(target))
            with open(target, "w", encoding="utf-8") as f:
                f.write("// main.js")
            self.assertEqual(idisc.find_main_js(root), target)
            self.assertEqual(idisc.resolve_target_path(root), target)
        finally:
            shutil.rmtree(root, ignore_errors=True)


class IdeSyntheticTests(unittest.TestCase):
    """Логика патча проверяется на минимальном фрагменте (без сети)."""

    def test_synthetic_gate(self):
        sample = ('class X{async confirmUserForService(t){if('
                  'this._authActor.send({type:"SIGN_IN"}),'
                  'this._cloudCodeMainService.resetIsTierGCPTos(),'
                  'this._productService.isGoogleInternal){'
                  'try{await this._cloudCodeMainService.loadCodeAssist(t)}'
                  'catch(e){}}}}')
        self.assertEqual(len(ip.IDE_RE.findall(sample)), 1)
        patched, results = ip.apply_patches(sample)
        self.assertTrue(results[0]["Applied"])
        self.assertIn(ip.JS_PATCH_PREFIX, patched)
        self.assertTrue(ip.is_already_patched(patched))
        again, _ = ip.apply_patches(patched)
        self.assertEqual(again, patched, "patch is not idempotent")
        reverted, n = ip.revert_in_place(patched)
        self.assertEqual(n, 1)
        self.assertEqual(reverted, sample)

    def test_legacy_format_detected(self):
        legacy = "resetIsTierGCPTos(),true"
        self.assertTrue(ip.is_already_patched(legacy))
        self.assertEqual(ip.revert_in_place(legacy)[1], 0)


class ArchiveCacheTests(unittest.TestCase):
    def test_architectures_have_distinct_cache_paths(self):
        base = "https://example.com/antigravity/stable/2.10.0-build/"
        x64 = _cache_path("cache", base + "linux-x64/Antigravity%20IDE.tar.gz")
        arm64 = _cache_path("cache", base + "linux-arm/Antigravity%20IDE.tar.gz")
        self.assertNotEqual(x64, arm64)


if __name__ == "__main__":
    unittest.main(verbosity=2)
