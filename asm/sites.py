import subprocess, sys
TBL=0x71cc00; N=0x71cbfc
sites = {
 # addr, end, asm
 0x44a76d: (0x44a7b0, f"movzx eax, byte ptr [ecx+0x1f]\ncmp eax, [{N:#x}]\njae 1f\npush dword ptr [eax*8+{TBL:#x}]\npop dword ptr [esp+0x4c]\npush dword ptr [eax*8+{TBL+4:#x}]\npop dword ptr [esp+0x50]\n1:"),
 0x453d56: (0x453d98, f"cmp esi, [{N:#x}]\njae 1f\npush dword ptr [esi*8+{TBL:#x}]\npop dword ptr [esp+0x18]\npush dword ptr [esi*8+{TBL+4:#x}]\npop dword ptr [esp+0x1c]\n1:"),
 0x45997b: (0x4599b8, f"movzx eax, byte ptr [ecx+0x1f]\ncmp eax, [{N:#x}]\njae 1f\npush dword ptr [eax*8+{TBL:#x}]\npop dword ptr [esp+0x3c]\npush dword ptr [eax*8+{TBL+4:#x}]\npop dword ptr [esp+0x40]\n1:"),
 0x4869e7: (0x486a28, f"cmp eax, [{N:#x}]\njae 1f\npush dword ptr [eax*8+{TBL:#x}]\npop dword ptr [esp+0x48]\npush dword ptr [eax*8+{TBL+4:#x}]\npop dword ptr [esp+0x4c]\n1:"),
 0x48a9fb: (0x48aa3d, f"cmp eax, [{N:#x}]\njae 1f\npush dword ptr [eax*8+{TBL:#x}]\npop dword ptr [esp+0x24]\npush dword ptr [eax*8+{TBL+4:#x}]\npop dword ptr [esp+0x28]\n1:"),
}
out=[]
for a,(end,code) in sites.items():
    src=".intel_syntax noprefix\n.text\n"+code+"\n"
    open('s.S','w').write(src)
    subprocess.check_call(['as','--32','-o','s.o','s.S'])
    subprocess.check_call(['ld','-m','elf_i386','-e','0','-Ttext=%#x'%a,'--oformat','binary','-o','s.bin','s.o'])
    b=open('s.bin','rb').read()
    n=end-a
    # trim trailing section padding: assemble length from symbol-free approach: use objdump size of .text
    sz=int(subprocess.check_output(['size','-A','s.o']).decode().split('.text')[1].split()[0])
    b=b[:sz]
    assert sz<=n,(hex(a),sz,n)
    b=b+b'\x90'*(n-sz)
    out.append((a,b.hex()))
    print(hex(a),sz,n,b.hex())
