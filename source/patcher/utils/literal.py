"""Общий бинарный патч по литералу `ineligible` -> `inexigible`.

Перенесено из ag-unblock-rs (kilobyt1/ag-unblock-rs, src/patcher.rs).
Вместо набора архитектурно-зависимых machine-code гейтов используется
замена 10-байтового литерала protobuf на такой же по длине литерал:
ни смещения, ни размер файла не меняются,patch работает на x64/ARM64
и на любой ОС без разборки инструкций.
"""
import os

# Оба литерала ровно по 10 байт — размер файла invariant.
OLD = b"ineligible"
NEW = b"inexigible"


class LiteralGate:
    """Гейт-совместимый объект для apply_patches_to_data().

    Предоставляет `orig`/`fix`/`desc`, поэтому валидация из utils/atomic.py
    проверяет границы, размер и совпадение исходных байт перед записью.
    """

    orig = OLD
    fix = NEW
    desc = "ineligible -> inexigible (client gate)"


GATE = LiteralGate()
ALL_GATES = [(GATE, GATE.desc)]


def count_subslice(data, needle):
    """Количество неперекрывающихся вхождений `needle` в `data`."""
    if not needle or len(data) < len(needle):
        return 0
    count = 0
    pos = 0
    step = len(needle)
    while True:
        idx = data.find(needle, pos)
        if idx < 0:
            return count
        count += 1
        pos = idx + step


def offsets_of(data, needle=OLD):
    """Смещения всех неперекрывающихся вхождений `needle` в `data`."""
    if not needle or len(data) < len(needle):
        return []
    out = []
    pos = 0
    step = len(needle)
    while True:
        idx = data.find(needle, pos)
        if idx < 0:
            return out
        out.append(idx)
        pos = idx + step


def replace_subslice(data, old=OLD, new=NEW):
    """Заменяет все вхождения `old` на `new` в изменяемом `data`.

    Длины обязаны совпадать (иначе смещения поплывут). Возвращает число
    замен. Используется и для патча, и для отката на месте (NEW -> OLD).
    """
    if len(old) != len(new):
        raise ValueError("literal patch must preserve file size")
    offs = offsets_of(data, old)
    for idx in offs:
        data[idx:idx + len(old)] = new
    return len(offs)


def status_of_data(data):
    """'patched' | 'unpatched' | 'unknown' по счётчикам литералов.

    Частично пропатченный файл (есть и OLD, и NEW) считается unpatched —
    оставшиеся OLD-вхождения будут заменены, как в upstream.
    """
    n_old = count_subslice(data, OLD)
    n_new = count_subslice(data, NEW)
    if n_new > 0 and n_old == 0:
        return "patched"
    if n_old > 0:
        return "unpatched"
    return "unknown"


def get_status(path):
    """('patched'|'unpatched'|'unknown', gate) — без исключений наружу."""
    if not path or not os.path.isfile(path):
        return ("unknown", None)
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError:
        return ("unknown", None)
    state = status_of_data(data)
    return (state, GATE if state != "unknown" else None)


def is_already_patched(path):
    return get_status(path)[0] == "patched"
