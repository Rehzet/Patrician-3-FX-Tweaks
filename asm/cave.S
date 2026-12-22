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
4:      cmp eax, 4                     /* 5 frame rates (was 16/32-bit colour) */
        jle 5f
        mov eax, 4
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
8:      cmp eax, 4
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

/* navclamp: jumped to from 0x4717ac in FUN_00471780 (sea chart drawing). The chart
   texture (TEX16036, Vollansichtskarte.bmp) is 2400 x 1800 and is copied 1:1 from the
   scroll position, so a wider/taller view repeats it. Clamp the view to the map;
   the game already clears the area right of the view. */
navclamp:
        mov edi, [esi+0x30]
        cmp edi, 1800
        jle 30f
        mov edi, 1800
        mov [esi+0x30], edi
30:     mov edx, [esi+0x2c]
        cmp edx, 2400
        jle 31f
        mov edx, 2400
        mov [esi+0x2c], edx
31:     push 0x4717b2
        ret

/* scaleset: replaces FUN_00428210 (full-screen map scale). The original used
   W/2400 and H/1800, stretching the 4:3 map. Use one scale s = min(W/2400, H/1800)
   so the map keeps its shape, centred: x = wx*s + offX, y = wy*s + offY. The offsets
   are stored as doubles that the three placement sites now add. */
        .set C2400,  0x66d4d0
        .set C1800,  0x66d4c8
        .set CHALF,  0x66d4d8
        .set D_XH,   0x71cbc0     /* offX + 0.5 */
        .set D_YH,   0x71cbc8     /* offY + 0.5 */
        .set D_XW,   0x71cbd0     /* offX / s   */
        .set D_YW,   0x71cbd8     /* offY / s   */
        .set D_TMP,  0x71cbe0
scaleset:
        xor eax, eax
        mov [ecx+0x24c], eax
        mov [ecx+0x260], eax
        fild dword ptr [ecx+0x2c]
        fdiv qword ptr [C2400]          /* sx */
        fild dword ptr [ecx+0x30]
        fdiv qword ptr [C1800]          /* sy, sx */
        fcomi st, st(1)
        jb 40f
        fstp st(0)                      /* s = sx */
        jmp 41f
40:     fstp st(1)                      /* s = sy */
41:     fst qword ptr [ecx+0x268]
        fst qword ptr [ecx+0x270]
        fld st(0)
        fmul qword ptr [C2400]
        fstp qword ptr [D_TMP]
        fild dword ptr [ecx+0x2c]
        fsub qword ptr [D_TMP]
        fmul qword ptr [CHALF]          /* offX, s */
        fld st(0)
        fadd qword ptr [CHALF]
        fstp qword ptr [D_XH]
        fdiv st, st(1)
        fstp qword ptr [D_XW]
        fld st(0)
        fmul qword ptr [C1800]
        fstp qword ptr [D_TMP]
        fild dword ptr [ecx+0x30]
        fsub qword ptr [D_TMP]
        fmul qword ptr [CHALF]          /* offY, s */
        fld st(0)
        fadd qword ptr [CHALF]
        fstp qword ptr [D_YH]
        fdiv st, st(1)
        fstp qword ptr [D_YW]
        fstp st(0)
        ret

/* chartsize: replaces "call 0x410580" (texture size) at 0x4751f8 and 0x4760e7, the two
   places that limit the sea chart's scrolling by its background texture size. The
   texture may carry a black margin (so a view wider/taller than the map shows black
   instead of repeating); scrolling still stops at the map itself, 2400 x 1800. */
chartsize:
        push dword ptr [esp+8]
        push dword ptr [esp+8]
        call 0x410580
        add esp, 8
        mov ecx, [esp+8]
        cmp dword ptr [ecx], 2400
        jle 50f
        mov dword ptr [ecx], 2400
50:     cmp dword ptr [ecx+4], 1800
        jle 51f
        mov dword ptr [ecx+4], 1800
51:     ret

/* mkey: M opens the interactive sea chart, as clicking the sea minimap does
   (0x493d77: chart vfunc 0xcc/0x34 with 1, town view [0x70882c] with 0); a second M
   goes back to the town. In the full-screen map, M closes it like F12. The game keeps one
   byte per virtual key at 0x6E26B0 + VK; F12 (0x7B) is 0x6E272B, M (0x4D) is 0x6E26FD.
   M's state is merged into F12's byte and cleared, then the original code goes on
   reading F12: at 0x44B0EA (game screen: open the map, FUN_0044a3f0) and at 0x428A43
   (map screen: close it). */
mkey_open:
        mov al, byte ptr [0x6e26fd]
        test al, al
        jz 61f
        mov byte ptr [0x6e26fd], 0
        pushad
        mov ecx, [0x6f34c0]             /* sea chart (CNavMap) */
        test ecx, ecx
        jz 60f
        call 0x406880                   /* visible? */
        test al, al
        setz bl                         /* bl = 1: show the chart, 0: back to the town */
        movzx ebx, bl
        mov ecx, [0x6f34c0]
        push ebx
        mov eax, [ecx]
        call [eax+0xcc]
        mov ecx, [0x6f34c0]
        push ebx
        mov eax, [ecx]
        call [eax+0x34]
        xor ebx, 1                      /* the town view gets the opposite */
        mov ecx, [0x70882c]
        test ecx, ecx
        jz 60f
        push ebx
        mov eax, [ecx]
        call [eax+0xcc]
        mov ecx, [0x70882c]
        push ebx
        mov eax, [ecx]
        call [eax+0x34]
60:     popad
61:     mov al, byte ptr [0x6e272b]
        push 0x44b0ef
        ret
mkey_close:
        mov al, byte ptr [0x6e26fd]
        or byte ptr [0x6e272b], al
        mov byte ptr [0x6e26fd], 0
        mov al, byte ptr [0x6e272b]
        push 0x428a48
        ret
cave_end:
