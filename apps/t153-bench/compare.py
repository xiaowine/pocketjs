"""Compare t153-matrix and t153-aot CSVs from two runs of the same suite."""
import argparse
import csv
from collections import defaultdict
from pathlib import Path


def matrix(root):
    cases = {}
    with (root / 'matrix.csv').open() as stream:
        for layout, op, width, ns, digest in csv.reader(stream):
            key = (layout, op, width)
            if key in cases:
                raise ValueError(f'Duplicate matrix case {key}')
            cases[key] = (int(ns), digest)
    if len(cases) != 352:
        raise ValueError(f'Expected 352 cases in {root}, found {len(cases)}')
    return cases


def aot(root):
    totals = defaultdict(lambda: [0, 0, 0])
    traces = {}
    with (root / 'aot.csv').open() as stream:
        for row in csv.DictReader(stream):
            key = (int(row['scene']), int(row['tick']))
            if key in traces:
                raise ValueError(f'Duplicate AOT sample {key}')
            traces[key] = tuple(row[k] for k in ('name', 'list_hash', 'dirty_px', 'flushes'))
            for name in (row['name'], 'Total'):
                totals[name][0] += int(row['raster_ns'])
                totals[name][1] += int(row['flushes'])
                totals[name][2] += int(row['present_us'] or 0)
    if set(traces) != {(i, j) for i in range(16) for j in range(24)}:
        raise ValueError(f'Expected 24 ticks in each of 16 scenes in {root}')
    return traces, totals


def compare(left, right):
    a, b = matrix(left), matrix(right)
    if a.keys() != b.keys():
        raise ValueError('Matrix cases differ')
    for key in a:
        if a[key][1] != b[key][1]:
            raise ValueError(f'Output mismatch at {key}')
    traces, first = aot(left)
    other, second = aot(right)
    if traces != other:
        raise ValueError('AOT display lists, damage or flush counts differ')
    if (left / 'aot.sha256').exists() or (right / 'aot.sha256').exists():
        hashes = (left / 'aot.sha256').read_text().splitlines()
        if len(hashes) != 16 or hashes != (right / 'aot.sha256').read_text().splitlines():
            raise ValueError('AOT frame captures differ or are incomplete')
    x, y = [sum(ns for ns, _ in cases.values()) / 1e6 for cases in (a, b)]
    print(f'Matrix sum of medians (352 cases): {x:.3f} -> {y:.3f} ms ({(y/x-1)*100:+.2f}%)')
    print('AOT scene                    first ms  second ms    change   display FPS')
    for name in sorted(first, key=lambda n: n == 'Total'):
        (ns1, frames, us1), (ns2, _, us2) = first[name], second[name]
        fps = f'{frames*1e6/us1:.2f} -> {frames*1e6/us2:.2f}' if us1 and us2 else 'offscreen'
        print(f'{name:28} {ns1/frames/1e6:8.3f} {ns2/frames/1e6:10.3f} {(ns2/ns1-1)*100:+8.2f}%   {fps}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('first', type=Path)
    parser.add_argument('second', type=Path)
    args = parser.parse_args()
    compare(args.first, args.second)
