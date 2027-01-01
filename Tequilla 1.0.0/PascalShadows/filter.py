from pathlib import Path
import re,shutil,os
d=Path(os.environ["OUT"])
assert d.name=="shader-replace" and (d/'002e93a6cc2aa355.compute.dxil').is_file()
for name in re.findall(r'"([0-9a-f]{16}\.[a-z]+)"',Path(os.environ["RETIRED"]).read_text()):
 for f in d.glob(name+'.*'):f.unlink()
if (d/'raw').is_dir():shutil.rmtree(d/'raw')
print('active shaders',len(list(d.glob('*.dxil'))))
