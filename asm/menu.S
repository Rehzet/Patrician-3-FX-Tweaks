        .intel_syntax noprefix
/* Main menu at the chosen resolution: the menu keeps drawing its 800x600 screens into
   the top-left of the game's offscreen surface; each frame that area is stretched,
   keeping its shape, into the middle of the screen with black bars. */
        .set WIDTH,   0x6e27d0
        .set HEIGHT,  0x6e27d4
        .set NADDR,   0x71cbfc
        .set TBL,     0x71cc00
        .set GPPI,    0x66b2ac          /* GetPrivateProfileIntA */
        .set S_KEY,   0x69d43c          /* "AUFLOESUNG" */
        .set S_SEC,   0x69d448          /* "OPTIONS" */
        .set S_FILE,  0x69d430          /* ".\P2.CFG" */
        .set BLTRC,   0x6ce4f8          /* -> sgl_Blt_RC = dll base + 0xf380 */
        .set CURX,    0x6de640
        .set CURY,    0x6de638

        .set BLTFX,   0x71d800          /* DDBLTFX, 100 bytes (dwSize = 100) */
        .set MODE,    0x71d870          /* copy of the requested mode, 0x48 bytes */
        .set FLAG,    0x71d8c0
        .set OX,      0x71d8c4
        .set OY,      0x71d8c8
        .set SW,      0x71d8cc
        .set SH,      0x71d8d0
        .set RDST,    0x71d8d4          /* RECT */
        .set RSRC,    0x71d8e4          /* RECT */
        .set SAVE,    0x71d8f4          /* original mode pointer */
        .set RW,      0x71d8f8
        .set RH,      0x71d8fc

        .text
/* setmode(hwnd, mode): replaces the entry of FUN_004117a0. */
setmode:
        mov dword ptr [FLAG], 0
        mov eax, [0x71d900]
        test eax, eax
        jz 0f
        push eax
        mov ecx, [eax]
        call [ecx+8]                    /* Release our surface: modes change surfaces */
        mov dword ptr [0x71d900], 0
0:
        mov eax, [esp+8]
        cmp dword ptr [eax+8], 800
        jne 9f
        cmp dword ptr [eax+12], 600
        jne 9f
        /* menu request: the resolution chosen in P2.CFG */
        push S_FILE
        push 0
        push S_KEY
        push S_SEC
        call [GPPI]
        test eax, eax
        jle 9f
        mov ecx, [NADDR]
        cmp eax, ecx
        jl 1f
        lea eax, [ecx-1]
1:      mov ecx, [eax*8+TBL]
        mov edx, [eax*8+TBL+4]
        cmp ecx, 800
        jle 9f
        mov [RW], ecx
        mov [RH], edx
        /* copy the mode with the new size and call the original */
        push esi
        push edi
        mov esi, [esp+16]
        mov [SAVE], esi
        mov edi, MODE
        mov ecx, 18
        rep movsd
        pop edi
        pop esi
        mov ecx, [RW]
        mov [MODE+8], ecx
        mov ecx, [RH]
        mov [MODE+12], ecx
        push MODE
        push dword ptr [esp+8]
        call orig
        add esp, 8
        test eax, eax
        jnz 2f
        /* the screen refused it: the original 800x600 */
        push dword ptr [SAVE]
        push dword ptr [esp+8]
        call orig
        add esp, 8
        ret
2:      /* menu mode: the game believes it is 800x600 */
        push eax
        push ebx
        mov eax, [RW]
        shl eax, 16
        xor edx, edx
        mov ebx, 800
        div ebx                         /* eax = W*65536/800 */
        mov ecx, eax
        mov eax, [RH]
        shl eax, 16
        xor edx, edx
        mov ebx, 600
        div ebx                         /* eax = H*65536/600 */
        cmp eax, ecx
        jle 3f
        mov eax, ecx                    /* eax = s (16.16) */
3:      mov ecx, eax
        mov eax, 800
        mul ecx
        shr eax, 16
        mov [SW], eax
        mov eax, 600
        mul ecx
        shr eax, 16
        mov [SH], eax
        mov eax, [RW]
        sub eax, [SW]
        shr eax, 1
        mov [OX], eax
        mov eax, [RH]
        sub eax, [SH]
        shr eax, 1
        mov [OY], eax
        mov dword ptr [WIDTH], 800
        mov dword ptr [HEIGHT], 600
        mov dword ptr [CURX], 400
        mov dword ptr [CURY], 300
        mov dword ptr [FLAG], 1
        pop ebx
        pop eax
        ret
9:      push dword ptr [esp+8]
        push dword ptr [esp+8]
        call orig
        add esp, 8
        ret
orig:   mov eax, [0x6e27b0]             /* the instruction the hook replaced */
        push 0x4117a5
        ret

/* present(rect): replaces "call sgl_Blt_RC" at 0x40d6e1 (offscreen -> back buffer).
   In the menu the frame is copied as usual, then its top-left 800x600 is stretched,
   keeping its shape, into the middle of the back buffer with black bars. The copy
   goes through a small DirectDraw surface of our own (a surface can't be stretched
   onto itself). */
        .set TMP,     0x71d900          /* IDirectDrawSurface4* of our own, 800x600 */
        .set DDP,     0x71d904
        .set DESC,    0x71d980          /* DDSURFACEDESC2, 124 bytes */
present:
        cmp dword ptr [FLAG], 0
        je 8f
        pushad
        mov ebx, [BLTRC]
        sub ebx, 0xf380                 /* renderer DLL base */
        mov edi, [ebx+0x6e984]          /* current destination (back buffer) */
        test edi, edi
        jz 7f
        cmp dword ptr [edi+4], 4        /* a DirectDraw surface */
        jne 7f
        lea eax, [ebx+0xfd10]
        call eax                        /* the screen object: windowed primary? */
        cmp eax, edi
        je 7f
        mov ebp, [edi+0x48]
        test ebp, ebp
        jz 7f
        /* our surface, as big as the screen: it keeps the menu between frames */
        mov esi, [TMP]
        test esi, esi
        jz 1f
        push esi
        mov eax, [esi]
        call [eax+0x60]                 /* IsLost */
        test eax, eax
        jz 2f
        push esi
        mov eax, [esi]
        call [eax+8]                    /* Release */
        mov dword ptr [TMP], 0
1:      mov esi, [ebx+0x69220]          /* the renderer's IDirectDraw */
        test esi, esi
        jz 7f
        mov eax, [RH]
        mov [DESC+8], eax
        mov eax, [RW]
        mov [DESC+12], eax
        push 0
        push TMP
        push DESC
        push esi
        mov eax, [esi]
        call [eax+0x18]                 /* CreateSurface */
        test eax, eax
        jz 2f
        mov dword ptr [TMP], 0
        jmp 7f
2:      /* 1) the usual copy, into our surface instead of the back buffer */
        mov eax, [TMP]
        mov [edi+0x48], eax
        push dword ptr [esp+36]
        call 0x40fa40
        add esp, 4
        mov [edi+0x48], ebp
        mov dword ptr [RSRC], 0
        mov dword ptr [RSRC+4], 0
        mov dword ptr [RSRC+8], 800
        mov dword ptr [RSRC+12], 600
        mov eax, [OX]
        mov [RDST], eax
        add eax, [SW]
        mov [RDST+8], eax
        mov eax, [OY]
        mov [RDST+4], eax
        add eax, [SH]
        mov [RDST+12], eax
        mov esi, [TMP]
        /* 2) black */
        push BLTFX
        push 0x1000400                  /* DDBLT_COLORFILL | DDBLT_WAIT */
        push 0
        push 0
        push 0
        push ebp
        mov eax, [ebp]
        call [eax+0x14]
        /* 3) the menu, stretched into the middle */
        push 0
        push 0x1000000                  /* DDBLT_WAIT */
        push RSRC
        push esi
        push RDST
        push ebp
        mov eax, [ebp]
        call [eax+0x14]
        mov [0x71d910], eax
        test eax, eax
        jz 5f
        /* lost (mode change, task switch): a new one next frame */
        push esi
        mov eax, [esi]
        call [eax+8]
        mov dword ptr [TMP], 0
5:      popad
        xor eax, eax
        ret
7:      popad
8:      jmp 0x40fa40

/* mouse: replaces the entry of OnMouseMove (0x415a90). In the menu the cursor is
   mapped back from the stretched picture to the 800x600 menu. */
mouse:
        cmp dword ptr [FLAG], 0
        je 6f
        push edx
        mov eax, [esp+12]               /* point.x */
        sub eax, [OX]
        imul eax, eax, 800
        cdq
        idiv dword ptr [SW]
        test eax, eax
        jge 1f
        xor eax, eax
1:      cmp eax, 799
        jle 2f
        mov eax, 799
2:      mov [CURX], eax
        mov eax, [esp+16]               /* point.y */
        sub eax, [OY]
        imul eax, eax, 600
        cdq
        idiv dword ptr [SH]
        test eax, eax
        jge 3f
        xor eax, eax
3:      cmp eax, 599
        jle 4f
        mov eax, 599
4:      mov [CURY], eax
        pop edx
        xor eax, eax                    /* skip the game's own scaling */
        push 0x415a95
        ret
6:      mov eax, [WIDTH]
        push 0x415a95
        ret

/* Typing in a text field must not fire shortcuts. On key down the game sets
   [0x6E26B0 + VK] (shortcuts read that byte later, in the frame loop) and then passes
   the key to the screen; a text field being edited turns it into a character with
   FUN_00415cb0 (GetKeyboardState + ToAscii), which nothing else calls. */
        .set KEYS,    0x6e26b0
        .set TYPED,   0x71d7f0          /* key a text field took in this key event, or 0 */

/* typing: replaces "sub esp,0x104" at the entry of FUN_00415cb0. A space, a letter or a
   digit is taken out of the key table, so no shortcut on it fires (Space closes some
   windows, like Esc: 0x426370, 0x434d50, 0x448b8f), and noted for gamekey. */
typing:
        mov eax, [esp+4]                /* virtual key */
        cmp eax, 0x20
        je 2f
        cmp eax, 0x30
        jb 1f
        cmp eax, 0x39
        jbe 2f
        cmp eax, 0x41
        jb 1f
        cmp eax, 0x5a
        ja 1f
2:      mov byte ptr [eax+KEYS], 0
        mov [TYPED], eax
1:      sub esp, 0x104
        push 0x415cb6
        ret

/* pretype: replaces "call 0x40b220" at 0x44b395, where the game screen's key handler
   (0x44b360) first passes the key to the focused element (a text field, if any). */
pretype:
        mov dword ptr [TYPED], 0
        jmp 0x40b220

/* gamekey: replaces "cmp esi,0x1b; jne 0x44b3c5" at 0x44b39a, right after. If the
   text field took this key, the game screen ignores it (Pause, digit groups…). */
gamekey:
        cmp esi, [TYPED]
        mov dword ptr [TYPED], 0
        jne 3f
        push 0x44b89f                   /* end of the handler */
        ret
3:      cmp esi, 0x1b
        jne 4f
        push 0x44b39f
        ret
4:      push 0x44b3c5
        ret

cave_end:
