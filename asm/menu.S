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
        cmp dword ptr [MODE+0x20], 0    /* window mode: the window gets the chosen size */
        jne 22f                         /* (the first mode set doesn't resize it) */
        mov ecx, [esp+12]               /* hwnd */
        mov edx, [RW]
        mov eax, [RH]
        call winsize
22:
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
        /* borderless window: the game framed it, take the frame away again */
        test eax, eax
        jz 91f
        cmp dword ptr [BORDERLESS], 0
        je 91f
        mov edx, [esp+8]                /* mode */
        cmp dword ptr [edx+0x20], 0
        jne 91f
        push eax
        mov ecx, [esp+8]                /* hwnd */
        mov eax, [edx+12]
        mov edx, [edx+8]
        call winsize
        pop eax
91:     ret
orig:   mov eax, [0x6e27b0]             /* the instruction the hook replaced */
        push 0x4117a5
        ret

/* winsize(ecx = hwnd, edx = width, eax = height): the window for a client area of that
   size. Framed: as FUN_004117a0 does on later mode changes (0x411896), without moving
   it. Borderless (BORDERLESS, set by the tool): no title or border, as the game does in
   full screen (0x4117cb: style & 0xff3bffff), centred on the screen. */
        .set BORDERLESS, 0x71d944
        .set WINW,      0x71d948
        .set WINH,      0x71d94c
winsize:
        pushad
        mov esi, ecx
        mov [WINW], edx
        mov [WINH], eax
        cmp dword ptr [BORDERLESS], 0
        jne 5f
        push 7                          /* SM_CXFIXEDFRAME */
        call [0x66b4c0]
        lea ebp, [eax+eax]
        push 8                          /* SM_CYFIXEDFRAME */
        call [0x66b4c0]
        lea edi, [eax+eax]
        push 4                          /* SM_CYCAPTION */
        call [0x66b4c0]
        add edi, eax
        push 6                          /* SWP_NOMOVE | SWP_NOZORDER */
        mov eax, [WINH]
        add eax, edi
        push eax
        mov eax, [WINW]
        add eax, ebp
        push eax
        push 0
        push 0
        push 0
        push esi
        call [0x66b4bc]                 /* SetWindowPos */
        popad
        ret
5:      push -16                        /* GWL_STYLE */
        push esi
        call [0x66b4b4]                 /* GetWindowLongA */
        and eax, 0xff3bffff             /* no WS_CAPTION, no WS_THICKFRAME */
        push eax
        push -16
        push esi
        call [0x66b4b8]                 /* SetWindowLongA */
        push 0                          /* SM_CXSCREEN */
        call [0x66b4c0]
        sub eax, [WINW]
        sar eax, 1
        jns 6f
        xor eax, eax
6:      mov ebx, eax
        push 1                          /* SM_CYSCREEN */
        call [0x66b4c0]
        sub eax, [WINH]
        sar eax, 1
        jns 7f
        xor eax, eax
7:      push 0x24                       /* SWP_NOZORDER | SWP_FRAMECHANGED */
        push dword ptr [WINH]
        push dword ptr [WINW]
        push eax
        push ebx
        push 0
        push esi
        call [0x66b4bc]                 /* SetWindowPos */
        popad
        ret

/* present(rect): replaces "call sgl_Blt_RC" at 0x40d6e1 (offscreen -> back buffer).
   In the menu the frame is copied as usual, then its top-left 800x600 is stretched,
   keeping its shape, into the middle of the screen with black bars. The copy goes
   through a DirectDraw surface of our own (a surface can't be stretched onto itself).
   Full screen: the destination is the back buffer. Window mode: it is the primary
   surface (the whole desktop) and the renderer moves its copies to the window's client
   area (ClientToScreen, 0x50040d0 in ddraw_dll.dll), so our surface is as big as the
   screen, the menu lands at the window's position in it, and everything we draw is
   moved there too. */
        .set TMP,     0x71d900          /* IDirectDrawSurface of our own */
        .set DDP,     0x71d904
        .set DESC,    0x71d980          /* DDSURFACEDESC, 108 bytes */
        .set WINX,    0x71d920          /* POINT: client area on the screen (0, 0 full screen) */
        .set WINY,    0x71d924
        .set TW,      0x71d928          /* size of our surface */
        .set TH,      0x71d92c
        .set RFILL,   0x71d930          /* RECT */
        .set WINDOWED, 0x71d940
        .set GSM,     0x66b4c0          /* GetSystemMetrics */
        .set C2S,     0x66b4c4          /* ClientToScreen */
present:
        cmp dword ptr [FLAG], 0
        je 8f
        pushad
        mov ebx, [BLTRC]
        sub ebx, 0xf380                 /* renderer DLL base */
        mov edi, [ebx+0x6e984]          /* current destination */
        test edi, edi
        jz 7f
        cmp dword ptr [edi+4], 4        /* a DirectDraw surface */
        jne 7f
        mov ebp, [edi+0x48]
        test ebp, ebp
        jz 7f
        xor eax, eax
        mov [WINX], eax
        mov [WINY], eax
        mov [WINDOWED], eax
        mov eax, [RW]
        mov [TW], eax
        mov eax, [RH]
        mov [TH], eax
        lea eax, [ebx+0xfd10]
        call eax                        /* the screen object: windowed primary? */
        cmp eax, edi
        jne 1f
        /* window mode: where the client area is, and the whole screen for our surface */
        mov dword ptr [WINDOWED], 1
        push WINX
        push dword ptr [eax+0x4c]       /* the game window */
        call [C2S]
        push 0                          /* SM_CXSCREEN */
        call [GSM]
        mov [TW], eax
        push 1                          /* SM_CYSCREEN */
        call [GSM]
        mov [TH], eax
1:      /* our surface: it keeps the menu between frames */
        mov esi, [TMP]
        test esi, esi
        jz 3f
        push esi
        mov eax, [esi]
        call [eax+0x60]                 /* IsLost */
        test eax, eax
        jz 4f
        push esi
        mov eax, [esi]
        call [eax+8]                    /* Release */
        mov dword ptr [TMP], 0
3:      mov esi, [ebx+0x69220]          /* the renderer's IDirectDraw */
        test esi, esi
        jz 7f
        mov eax, [TH]
        mov [DESC+8], eax
        mov eax, [TW]
        mov [DESC+12], eax
        push 0
        push TMP
        push DESC
        push esi
        mov eax, [esi]
        call [eax+0x18]                 /* CreateSurface */
        test eax, eax
        jz 4f
        mov dword ptr [TMP], 0
        jmp 7f
4:      /* 1) the usual copy, into our surface instead of the destination */
        mov eax, [TMP]
        mov [edi+0x48], eax
        push dword ptr [esp+36]
        call 0x40fa40
        add esp, 4
        mov [edi+0x48], ebp
        mov ecx, [WINX]
        mov edx, [WINY]
        mov [RSRC], ecx
        mov [RSRC+4], edx
        lea eax, [ecx+800]
        mov [RSRC+8], eax
        lea eax, [edx+600]
        mov [RSRC+12], eax
        mov eax, [OX]
        add eax, ecx
        mov [RDST], eax
        add eax, [SW]
        mov [RDST+8], eax
        mov eax, [OY]
        add eax, edx
        mov [RDST+4], eax
        add eax, [SH]
        mov [RDST+12], eax
        mov esi, [TMP]
        /* 2) black: the whole back buffer, or in a window the bars only (no flicker) */
        cmp dword ptr [WINDOWED], 0
        jne 5f
        push BLTFX
        push 0x1000400                  /* DDBLT_COLORFILL | DDBLT_WAIT */
        push 0
        push 0
        push 0
        push ebp
        mov eax, [ebp]
        call [eax+0x14]
        jmp 6f
5:      mov ecx, [WINX]                 /* left: x .. x+OX */
        mov edx, [WINY]
        mov [RFILL], ecx
        mov [RFILL+4], edx
        mov eax, [RDST]
        mov [RFILL+8], eax
        mov eax, [RH]
        add eax, edx
        mov [RFILL+12], eax
        call fill
        mov eax, [RDST+8]               /* right: x+OX+SW .. x+W */
        mov [RFILL], eax
        mov eax, [RW]
        add eax, [WINX]
        mov [RFILL+8], eax
        call fill
        mov eax, [WINX]                 /* top: y .. y+OY */
        mov [RFILL], eax
        mov eax, [RW]
        add eax, [WINX]
        mov [RFILL+8], eax
        mov eax, [RDST+4]
        mov [RFILL+12], eax
        call fill
        mov eax, [RDST+12]              /* bottom: y+OY+SH .. y+H */
        mov [RFILL+4], eax
        mov eax, [RH]
        add eax, [WINY]
        mov [RFILL+12], eax
        call fill
6:      /* 3) the menu, stretched into the middle */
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
        jz 2f
        /* lost (mode change, task switch): a new one next frame */
        push esi
        mov eax, [esi]
        call [eax+8]
        mov dword ptr [TMP], 0
2:      popad
        xor eax, eax
        ret
7:      popad
8:      jmp 0x40fa40

/* fill: black RFILL on the destination (ebp) if it isn't empty. */
fill:
        mov eax, [RFILL+8]
        cmp eax, [RFILL]
        jle 1f
        mov eax, [RFILL+12]
        cmp eax, [RFILL+4]
        jle 1f
        push BLTFX
        push 0x1000400                  /* DDBLT_COLORFILL | DDBLT_WAIT */
        push 0
        push 0
        push RFILL
        push ebp
        mov eax, [ebp]
        call [eax+0x14]
1:      ret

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

/* Frames per second, chosen in the game's Options: the colour depth row (0x485ab6, its
   index at [options + 0x164], saved as FARBTIEFE in P2.CFG) now picks the frame rate;
   the game always uses 32-bit colour. FPSMS holds the shortest frame in ms for each
   index (written by the tool). Index 0 is the game's own 50 (FARBTIEFE's default), so
   the rates are stored as 50, 60, 75, 90, 100, 120, 144, 165, 240, no limit, 30: the
   30 comes last to keep 0 = 50, and + and - follow the shown order 30, 50 ... no limit
   (FPSLAST = no limit, FPSLOW = 30). */
        .set OPTIONS_OBJ, 0x6f34d8      /* -> the Options screen */
        .set FPSMS,   0x71ce40          /* 11 bytes */
        .set FPSLAST, 9
        .set FPSLOW,  10
        .set SETDEPTH, 0x71c8d7         /* cave.S setdepth(d): clamps 0..10, calls arrows */

/* fpswait: replaces "mov ecx,esi; sub ecx,eax; cmp ecx,0x14; jae; sub eax,esi;
   add eax,0x14; push eax" at 0x411c85 (FUN_00411c60, once per frame; eax = last frame,
   esi = now) with the same wait for the chosen frame time instead of 20 ms. */
fpswait:
        mov edx, [OPTIONS_OBJ]
        test edx, edx
        jz 1f
        mov edx, [edx+0x164]
        cmp edx, FPSLOW
        ja 1f
        movzx edx, byte ptr [FPSMS+edx]
        jmp 2f
1:      mov edx, 20
2:      mov ecx, esi
        sub ecx, eax                    /* time since the last frame */
        cmp ecx, edx
        jae 3f
        sub eax, esi
        add eax, edx
        push eax                        /* Sleep(what is left) */
        push 0x411c94
        ret
3:      push 0x411ca6                   /* Sleep(1) */
        ret

/* dnext / dprev: replace the + and - of the colour depth row, FUN_00429920 and
   FUN_00429960, which only knew 16 and 32 bits and asked the registry. */
dnext:
        mov eax, [ecx+8]
        cmp eax, FPSLOW
        jne 1f
        xor eax, eax                    /* 30 -> 50 */
        jmp 2f
1:      cmp eax, FPSLAST
        jae 2f                          /* no limit stays */
        inc eax
2:      push eax
        mov eax, SETDEPTH
        call eax
        ret
dprev:
        mov eax, [ecx+8]
        test eax, eax
        jnz 1f
        mov eax, FPSLOW                 /* 50 -> 30 */
        jmp 2f
1:      cmp eax, FPSLOW
        jae 2f                          /* 30 stays */
        dec eax
2:      push eax
        mov eax, SETDEPTH
        call eax
        ret

/* arrows2: replaces cave.S arrows (FUN_00429760, the modes object in ecx): turns the
   resolution buttons (+0xc -, +0x10 +) and the frame rate ones (+0x14 -, +0x18 +) on
   or off, with vfunc 0x34. */
arrows2:
        push ebx
        push esi
        push edi
        mov esi, ecx
        xor ebx, ebx                    /* bit0 res-, bit1 res+, bit2 fps-, bit3 fps+ */
        mov eax, [esi+4]
        test eax, eax
        jle 1f
        or ebx, 1
1:      mov edx, [NADDR]
        dec edx
        cmp eax, edx
        jge 2f
        or ebx, 2
2:      mov eax, [esi+8]
        cmp eax, FPSLOW
        je 3f
        or ebx, 4
3:      cmp eax, FPSLAST
        je 4f
        or ebx, 8
4:      xor edi, edi
5:      mov ecx, [esi+0xc+edi*4]
        test ecx, ecx
        jz 6f
        mov eax, ebx
        push ecx
        mov ecx, edi
        shr eax, cl
        pop ecx
        and eax, 1
        push eax
        mov eax, [ecx]
        call [eax+0x34]
6:      inc edi
        cmp edi, 4
        jl 5b
        pop edi
        pop esi
        pop ebx
        ret

cave_end:
