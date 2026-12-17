"""Check a git archive against its pinned revision without extracting any members."""
from pathlib import Path
import argparse
import hashlib
import subprocess
import zipfile
import re


def git(*args):
    return subprocess.check_output(['git', *args], cwd=Path(__file__).resolve().parents[1])


def verify(path, rev):
    commit = git('rev-parse', '--verify', '--end-of-options', rev + '^{commit}').decode().strip()
    entries = git('ls-tree', '-r', '-z', commit).split(b'\0')
    expected = {}
    for entry in filter(None, entries):
        metadata, name = entry.split(b'\t', 1)
        mode, kind, sha = metadata.split()
        if kind != b'blob' or mode not in (b'100644', b'100755'):
            raise ValueError('Non-regular entry in source tree')
        text = name.decode()
        if (re.search(r'(^|/)(node_modules|target|\.git|\.env|dist|test-results)(/|$)', text)
                or re.search(r'\.(db|sqlite(-wal|-shm)?|pem|pfx|key|exe|zip)$', text, re.I)):
            raise ValueError(f'Excluded file present {text}')
        expected['AXIOM/' + text] = sha.decode()
    with zipfile.ZipFile(path) as archive:
        if archive.comment != commit.encode('ascii'):
            raise ValueError('Archive commit mismatch')
        if archive.testzip() is not None:
            raise ValueError('Corrupt archive')
        files = [x for x in archive.infolist() if not x.is_dir()]
        if len(files) != len(expected) or {x.filename for x in files} != expected.keys():
            raise ValueError('Archive path set or count mismatch')
        for item in files:
            data = archive.read(item)
            sha = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
            if sha != expected[item.filename]:
                raise ValueError(f'Blob content mismatch {item.filename}')
    print(f'Verified {len(expected)} Git blobs and ZIP CRCs at {commit}')
    print(f'{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('--revision', default='HEAD')
    args = parser.parse_args()
    verify(args.archive, args.revision)
