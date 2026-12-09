import sys,struct
# mapcanvas.py SRC.bmp OUT.bmp W H  -> W x H black canvas with the map scaled uniformly and centred
src=open(sys.argv[1],'rb').read(); out=sys.argv[2]; W=int(sys.argv[3]); H=int(sys.argv[4])
pix=struct.unpack_from('<I',src,10)[0]; w=struct.unpack_from('<i',src,18)[0]; h=struct.unpack_from('<i',src,22)[0]; st=(w+3)&~3
pal=src[54:pix]; ncol=len(pal)//4
black=min(range(ncol), key=lambda i: pal[i*4]+pal[i*4+1]+pal[i*4+2])
s=min(W/2400,H/1800); mw=int(2400*s+0.5); mh=int(1800*s+0.5); ox=int((W-2400*s)/2+0.5); oy=int((H-1800*s)/2+0.5)
nst=(W+3)&~3; body=bytearray([black])*(nst*H)
xs=[c*w//mw for c in range(mw)]
for r in range(mh):
    sy=r*h//mh; srow=pix+(h-1-sy)*st; row=src[srow:srow+st]
    frow=(H-1-(oy+r))*nst+ox
    body[frow:frow+mw]=bytes(row[x] for x in xs)
hdr=bytearray(src[:pix]); struct.pack_into('<I',hdr,2,len(hdr)+len(body)); struct.pack_into('<i',hdr,18,W); struct.pack_into('<i',hdr,22,H); struct.pack_into('<I',hdr,34,len(body))
open(out,'wb').write(hdr+body); print('black',black,'map',mw,mh,'at',ox,oy)
