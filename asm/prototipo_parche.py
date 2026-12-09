import struct, sys, subprocess
src = sys.argv[1]; dst = sys.argv[2]
ENTRIES = [(800,600),(1024,768),(1280,720),(1366,768),(1600,900),(1920,1080),(1920,1200),(2560,1080),(2560,1440)]
d = bytearray(open(src,'rb').read())
def foff(va):
    if 0x401000 <= va < 0x66b000: return va-0x400000
    if 0x716000 <= va < 0x71d000: return va-0x716000+0x2cd000
    raise Exception(hex(va))
def put(va, b, expect=None):
    o=foff(va)
    if expect is not None: assert d[o:o+len(expect)]==expect, (hex(va), d[o:o+len(expect)].hex())
    d[o:o+len(b)]=b
CAVE=0x71c880
cave=open('cave.bin','rb').read()
put(CAVE, cave)
offs={'select':0,'next':0x27,'prev':0x32,'avail':0x3d,'setdepth':0x57,'arrows':0x7b,'resize':0xd3}
def jmp(src_va, tgt): return b'\xe9'+struct.pack('<i', tgt-(src_va+5))
for va,name in [(0x429540,'select'),(0x429880,'next'),(0x4298d0,'prev'),(0x4296d0,'avail'),(0x4295f0,'setdepth'),(0x429760,'arrows')]:
    put(va, jmp(va, CAVE+offs[name]))
put(0x4506b0, bytes.fromhex('3dffffffff'), bytes.fromhex('3d00040000'))
put(0x4506c0, b'\x90'*6, bytes.fromhex('0f85ff010000'))
put(0x4506c6, jmp(0x4506c6, CAVE+offs['resize'])+b'\x90', bytes.fromhex('8b86900a0000'))
put(0x450bd5, bytes.fromhex('3dffffffff'), bytes.fromhex('3d00040000'))
put(0x450be1, b'\x90\x90', bytes.fromhex('7545'))
put(0x450ddb, bytes.fromhex('2dffffffff'), bytes.fromhex('2d00040000'))
put(0x450757, jmp(0x450757, CAVE+0x13c), bytes.fromhex('6a02518bcc'))
put(0x428210, jmp(0x428210, CAVE+0x1a4), bytes.fromhex('83ec08db41'))
def call(src_va, tgt): return b'\xe8'+struct.pack('<i', tgt-(src_va+5))
put(0x4751f8, call(0x4751f8, CAVE+0x243), bytes.fromhex('e883b3f9ff'))
put(0x4760e7, call(0x4760e7, CAVE+0x243), bytes.fromhex('e894a4f9ff'))
for va,dd in [(0x428db0,0x71cbc0),(0x428e24,0x71cbc0),(0x428de4,0x71cbc8),(0x428e59,0x71cbc8)]:
    put(va, b'\xdc\x05'+struct.pack('<I',dd), bytes.fromhex('dc05d8d46600'))
put(0x4284e6, b'\xdc\x05'+struct.pack('<I',0x71cbd8)+b'\x90\x90', bytes.fromhex('dd5c2434dd442434'))
put(0x428500, b'\xdc\x05'+struct.pack('<I',0x71cbd0)+b'\x90\x90', bytes.fromhex('dd5c2438dd442438'))
put(0x44b0ea, jmp(0x44b0ea, CAVE+0x276), bytes.fromhex('a02b276e00'))
put(0x428a43, jmp(0x428a43, CAVE+0x293), bytes.fromhex('a02b276e00'))
put(0x42838b, bytes.fromhex('eb11'), bytes.fromhex('7411'))
put(0x485a7c, struct.pack('<I',0x71cc80), struct.pack('<I',0x6a0278))
for line in open('sites.out'):
    a,h=line.split(); put(int(a,16), bytes.fromhex(h))
put(0x71cbfc, struct.pack('<I', len(ENTRIES)))
for i,(w,h) in enumerate(ENTRIES):
    put(0x71cc00+i*8, struct.pack('<II',w,h))
    s=('%d x %d'%(w,h)).encode()
    put(0x71ccc0+i*12, s+b'\0'*(12-len(s)))
    put(0x71cc80+i*4, struct.pack('<I',0x71ccc0+i*12))
# .rsrc header: executable, full virtual size
pe=struct.unpack_from('<I',d,0x3c)[0]; opt=struct.unpack_from('<H',d,pe+20)[0]
sh=pe+24+opt+3*40
assert d[sh:sh+5]==b'.rsrc'
struct.pack_into('<I',d,sh+8,0x7000)
ch=struct.unpack_from('<I',d,sh+36)[0]; struct.pack_into('<I',d,sh+36,ch|0xA0000020)
open(dst,'wb').write(d)
print('ok', len(ENTRIES))
