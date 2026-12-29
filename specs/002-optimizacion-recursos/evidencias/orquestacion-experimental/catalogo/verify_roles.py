#!/usr/bin/env python3
import hashlib,json
from pathlib import Path
R=Path(__file__).resolve().parent
lock=json.loads((R/'source-lock.json').read_text(encoding='utf-8'))['origin_sha256']
repo_prefix='datos/medsp1000/'
checked=[]
for key,expected in lock.items():
    if key.startswith(repo_prefix) and '/sp_actor/' not in key:
        p=R/'sources/original-roles'/Path(key).relative_to(repo_prefix)
        got=hashlib.sha256(p.read_bytes()).hexdigest()
        assert got==expected,(key,got,expected)
        checked.append(key)
assert len(checked)==11
print(json.dumps({'role_files_checked':len(checked),'all_sha256_match':True,'C_used':False},indent=2))
