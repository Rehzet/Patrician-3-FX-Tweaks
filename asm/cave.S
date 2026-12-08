        .intel_syntax noprefix
        .set NADDR,   0x71cbfc
        .set TBL,     0x71cc00
        .set WIDTH,   0x6e27d0
        .set HEIGHT,  0x6e27d4
        .set ARROWS,  0x71c880 + (arrows - cave_start)
        .text
        .globl cave_start
cave_start:
/* select(i): thiscall, ret 4.  Replaces FUN_00429540. */
select:
        mov eax, [esp+4]
        test eax, eax
        jge 1f
        xor eax, eax
1:      mov edx, [NADDR]
        cmp eax, edx
        jl 2f
        lea eax, [edx-1]
2:      mov [ecx+4], eax
        push ecx
        call arrows
        pop ecx
        mov eax, [ecx+4]
        ret 4
/* next(): replaces FUN_00429880 */
next:
        mov eax, [ecx+4]
        inc eax
        push eax
        call select
        ret
/* prev(): replaces FUN_004298d0 */
prev:
        mov eax, [ecx+4]
        dec eax
        push eax
        call select
        ret
/* available(i): replaces FUN_004296d0, ret 4 */
avail:
        mov eax, [esp+4]
        test eax, eax
        jl 3f
        cmp eax, [NADDR]
        jge 3f
        mov al, 1
        ret 4
3:      xor eax, eax
        ret 4
/* setdepth(d): replaces FUN_004295f0, ret 4 */
setdepth:
        mov eax, [esp+4]
        test eax, eax
        jge 4f
        xor eax, eax
4:      cmp eax, 1
        jle 5f
        mov eax, 1
5:      mov [ecx+8], eax
        push ecx
        call arrows
        pop ecx
        mov eax, [ecx+8]
        ret 4
/* arrows(): replaces FUN_00429760. Buttons at +0xc res-, +0x10 res+, +0x14 depth-, +0x18 depth+ */
arrows:
        push ebx
        push esi
        push edi
        mov esi, ecx
        xor ebx, ebx            /* bit0 res-, bit1 res+, bit2 d-, bit3 d+ */
        mov eax, [esi+4]
        test eax, eax
        jle 6f
        or ebx, 1
6:      mov edx, [NADDR]
        dec edx
        cmp eax, edx
        jge 7f
        or ebx, 2
7:      mov eax, [esi+8]
        test eax, eax
        jle 8f
        or ebx, 4
8:      cmp eax, 1
        jge 9f
        or ebx, 8
9:      xor edi, edi
10:     mov ecx, [esi+0xc+edi*4]
        test ecx, ecx
        jz 11f
        mov eax, ebx
        mov edx, edi
        push ecx
        mov ecx, edx
        shr eax, cl
        pop ecx
        and eax, 1
        push eax
        mov eax, [ecx]
        call [eax+0x34]
11:     inc edi
        cmp edi, 4
        jl 10b
        pop edi
        pop esi
        pop ebx
        ret
/* resize: jumped to from 0x4506c6 with esi = game screen. Fits the 1280 frame to the real size. */
resize:
        pushad
        mov edi, [WIDTH]
        sub edi, 284
        mov ebx, [HEIGHT]
        sub ebx, 600
        lea ecx, [esi+0xa90]       /* top bar */
        mov eax, [ecx+0xa0]
        test eax, eax
        jz 12f
        mov eax, [eax]
        test eax, eax
        jz 12f
        mov [eax+8], edi
12:     lea ecx, [esi+0xdf0]       /* lower-right panel */
        mov eax, [ecx+0xa0]
        test eax, eax
        jz 13f
        mov eax, [eax]
        test eax, eax
        jz 13f
        mov [eax+0xc], ebx
13:     lea ecx, [esi+0xdf0]
        push 600
        push edi
        mov eax, [ecx]
        call [eax+0x78]
        popad
        mov eax, [esi+0xa90]
        push 0x4506cc
        ret

/* mapsec: jumped to from 0x450757 (push 2 / push ecx / mov ecx,esp before loading
   accelMap.ini). Picks section 3+i for the table entry that matches the current
   width/height, so each resolution gets its own full-screen map; 2 if none. */
mapsec:
        mov eax, [WIDTH]
        mov edx, [HEIGHT]
        xor ecx, ecx
20:     cmp ecx, [NADDR]
        jae 22f
        cmp eax, [ecx*8+TBL]
        jne 21f
        cmp edx, [ecx*8+TBL+4]
        je 23f
21:     inc ecx
        jmp 20b
22:     mov ecx, -1
23:     lea eax, [ecx+3]
        push eax
        push ecx
        mov ecx, esp
        push 0x45075c
        ret
cave_end:
