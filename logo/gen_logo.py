"""The proposed Reso logo: one closed three-wire track that writes "reso", as a working circuit.

    python3 gen_logo.py [--check] [reso]   # writes reso_logo_new*.png and .gif next to this script

Always simulates the result with the reso CLI (default: ../target/release/reso) and stops if
the circuit is wrong; --check does only that and writes nothing. Needs numpy and Pillow.

The track is PATH, a list of corners (x, y, radius), in units of Z pixels. 40 stages (wire ->
input -> output) form a loop per lane, so the picture repeats every 8 steps. Things to know:
- The e and the o cross over themselves. Crossings link straight across only, so each of the
  nine beads keeps a black hairline between the two wires (`build`), and `nib` removes wire
  pixels that touch a bead from the wrong side. Without that, slanted lanes leak.
- An input that touches an output or logic is no longer a crossing: keep the version tag's
  feed away from its purple links, and stage seams away from the beads (`make_cuts`).
- Each gate's output must touch only its own diamond.
"""
import glob,math,subprocess,sys,tempfile
from collections import Counter,defaultdict
from pathlib import Path
import numpy as np
from PIL import Image
PAL={'o':(128,64,0),'O':(255,128,0),'s':(0,64,128),'S':(0,128,255),'l':(64,128,0),'L':(128,255,0),
'&':(0,128,64),'^':(0,255,128),'+':(64,0,128),'=':(128,0,255),'.':(0,0,0)}
COL='osl'; Z=2
LW,GAP,TN=6,2,3; HW=(3*LW+2*GAP)/2; TH=(3*TN+2*GAP)/2
K=.27; H=56; UP=-(HW+6+TH); DN=H+2*HW+4
RX,RA=0,34; EL,ER=64,110; SL,SR=139,183; OL,OR=213,263
DR=21; CX=OR+HW+8+DR; XR=CX+2*DR+38; CY=(UP+DN)/2-1
P,ON,NSEG=8,5,40; CH=.75; SEAM=2.2
PATH=[(RX,DN,20),(RX,0,19),(RA,0,14),(RA,H/2,14),(ER,H/2,14),(ER,0,14),(EL,0,14),(EL,H,15),(SR,H,14),(SR,H/2,14),
 (SL,H/2,14),(SL,0,14),(OR,0,22),(OR,H,22),(OL,H,20),(OL,UP,11),(XR,UP,20),(XR,DN,24)]
MX,MT,MB=12,24,12
W=int((XR+2*HW+K*(DN-UP+2*HW)+2*MX)*Z); Hh=int((DN-UP+HW+TH+MT+MB)*Z)
X0=-HW-MX; Y0=UP-TH-MT
PX,PY=np.meshgrid(np.arange(W),np.arange(Hh))
Y=(PY+.5)/Z+Y0; Xs=(PX+.5)/Z+X0; X=Xs-K*(DN+HW-Y)      # X, Y: before the slant

def prims():
    n=len(PATH);out=[];s=0;pts=[]
    for i,(x,y,R) in enumerate(PATH):
        a,b=PATH[i-1],PATH[(i+1)%n]
        u=np.sign([x-a[0],y-a[1]]).astype(float);v=np.sign([b[0]-x,b[1]-y]).astype(float)
        p=np.array((x,y),float);pts.append((p-u*R,p+v*R,u,v,R))
    for i,(a,b,u,v,R) in enumerate(pts):
        out.append(('A',s,R*math.pi/2,a+v*R,-v,u[0]*v[1]-u[1]*v[0],u,R));s+=R*math.pi/2
        L=float(np.dot(pts[(i+1)%n][0]-b,v)); assert L>=-1e-6,(PATH[i],L)
        if L>1e-6: out.append(('L',s,L,b,v,0,v,0));s+=L
    return out,s
PR,TOT=prims()
def trace(pr,x,y):
    """Position along the track, offset across it, and local scale; nan outside."""
    k,s,L,c,u,turn,d,R=pr; qx,qy=x-c[0],y-c[1]
    if k=='L':
        t=qx*u[0]+qy*u[1]; off=u[0]*qy-u[1]*qx; ok=(t>=0)&(t<L); sc=np.ones_like(t); S=s+t
    else:
        rad=np.hypot(qx,qy); off=(R-rad)*turn; a=np.arctan2(qx*d[0]+qy*d[1],qx*u[0]+qy*u[1])
        ok=(a>=0)&(a<math.pi/2); S=s+a*R
        sc=1+(rad/R-1)*np.clip(np.minimum(a,math.pi/2-a)*R/6,0,1)   # eased in, so seams stay whole
    return ok&(abs(off)<=HW+1.5),S,off,sc
def s_at(x,y):
    r=[]
    for pr in PR:
        ok,s,off,_=trace(pr,np.array([x+.01]),np.array([y+.01]))
        if ok[0] and abs(off[0])<1.5: r.append(float(s[0]))
    return sorted(r)
CROSS=[(EL,H/2),(OL,0)]
S_THIN=s_at(OL,0)[1]+HW+.5; S_B0=s_at(XR-26,DN)[0]; S_B1=s_at(RX+22,DN)[0]
smooth=lambda t:(lambda t:t*t*(3-2*t))(np.clip(t,0,1))
def width(s):
    w=np.full_like(s,float(LW)); a=(s>=S_THIN)&(s<S_B0); b=s>=S_B0
    w[a]=LW+(TN-LW)*smooth((s[a]-S_THIN)/15); w[b]=TN+(LW-TN)*np.clip((s[b]-S_B0)/(S_B1-S_B0),0,1)
    return w
ZERO=157                                 # the center of the version's 0, where it is fed
def make_cuts():
    bad=[]
    for x,y in CROSS:
        for i,s in enumerate(s_at(x,y)):
            bad.append((s-HW-10,s+(37 if (x==OL and i==1) else HW+8)))
    sf=s_at(ZERO,0)[0]; bad.append((sf-10,sf+10))
    sx=s_at(XR,CY)[0]; bad.append((sx-(CY-UP-20+31+6),sx+(DN-CY-24+38+6)))
    bad.sort(); m=[]
    for a,b in bad:
        if m and a<=m[-1][1]+1: m[-1]=(m[-1][0],max(b,m[-1][1]))
        else: m.append((a,b))
    iv=[(b,m[(i+1)%len(m)][0]+(TOT if i==len(m)-1 else 0)) for i,(a,b) in enumerate(m)]
    for T in np.arange(15,70,.05):
        c=[]
        for a,b in iv:
            n=round((b-a)/T)+1
            c+=[(a+b)/2] if n==1 else [a+(b-a)*j/(n-1) for j in range(n)]
        if len(c)==NSEG: return sorted(x%TOT for x in c)
    raise SystemExit('no cuts')
C=make_cuts()
def on(seg,l,t): return ((seg-t+[0,2,4][l])%P)<ON
N4=((1,0),(-1,0),(0,1),(0,-1)); N8=N4+((1,1),(1,-1),(-1,1),(-1,-1))
seam={}; ori={}
def build(t=0):
    g=np.full((Hh,W),'.'); tag={}; seam.clear(); ori.clear()
    lay=[]
    for pr in PR:
        ok,s,off,sc=trace(pr,X,Y); w=width(s); hw=(3*w+2*GAP)/2
        i=np.floor((off+hw)/(w+GAP)); into=off+hw-i*(w+GAP); lane=np.where(ok&(i>=0)&(i<3)&(into<w),i,-1).astype(int)
        lay.append((pr,ok,s,off,sc,lane,into-w/2))
    hz=[l for l in lay if l[0][0]=='L' and l[0][4][0]!=0]; vt=[l for l in lay if l[0][0]=='L' and l[0][4][1]!=0]
    block=np.zeros((Hh,W),bool); own={}
    for cx,cy in CROSS:                  # nine beads; each wire runs up to its bead as a wedge
        zone=(abs(X-cx)<=HW+1)&(abs(Y-cy)<=HW+1)
        h=next(l for l in hz if (l[1]&zone).sum()>100); v=next(l for l in vt if (l[1]&zone).sum()>100)
        step=LW+GAP
        near=lambda a: a-step*np.clip(np.round(a/step),-1,1)
        dx,dy=near(X-cx),near(Y-cy); m=LW/2+1
        cell=zone&(abs(dx)<=m)&(abs(dy)<=m)
        bead=cell&(dx*dx+dy*dy<=2.45**2)
        g[bead]='+'; block|=bead|(cell&(abs(abs(dx)-abs(dy))<.55))
        both=cell&~block&(h[5]>=0)&(v[5]>=0)
        for name,l,c in(('h',h,both&(abs(dx)>abs(dy))),('v',v,both&(abs(dy)>abs(dx)))): own[cx,name]=(l,c)
        own[cx,'both']=both
    taken=np.zeros((Hh,W),bool)
    for l in lay:
        pr,ok,s,off,sc,lane,_=l
        m=(lane>=0)&~block&~taken
        for (cx,n),o in own.items():
            if n=='both': m&=~o
        for (cx,n),o in own.items():
            if n!='both' and o[0] is l: m|=o[1]
        ys,xs=np.nonzero(m)
        u=s[m]+CH*(abs(off[m])-HW/2); k=sc[m]; ln=lane[m]
        d=(u[:,None]-np.array(C)[None])%TOT; j=np.argmin(d,axis=1); dd=d[np.arange(len(j)),j]*k
        o='h' if abs(pr[4][0])==1 else 'v'
        for y,x,seg,q,a in zip(ys.tolist(),xs.tolist(),j.tolist(),dd.tolist(),ln.tolist()):
            if q<2*SEAM: c='+' if q<SEAM else '='; g[y,x]=c; seam[x,y]=(seg,a,c)
            else:
                g[y,x]=COL[a].upper() if on(seg,a,t) else COL[a]; tag[x,y]=(seg,a)
                if pr[0]=='L': ori[x,y]=o
        taken|=m
    g=g.tolist(); clean(g,tag); return g,tag
def nib(g):
    """Around beads, wires may only touch along their own direction."""
    for y in range(1,Hh-1):
        for x in range(1,W-1):
            o=ori.get((x,y))
            if o and g[y][x] in 'oslOSL':
                n=((x,y-1),(x,y+1)) if o=='h' else ((x-1,y),(x+1,y))
                if any(g[b][a]=='+' and (a,b) not in seam and (a,b) not in GATE for a,b in n): g[y][x]='.'
GATE=set()
def lint(g,tag):
    out=[]
    for (x,y),(i,l,k) in seam.items():
        if g[y][x]=='.': continue
        for dx,dy in N4:
            q=(x+dx,y+dy); c=g[q[1]][q[0]]
            if c=='.': continue
            if q in seam: bad=seam[q][:2]!=(i,l)
            elif q in tag: bad=tag[q]!=((i-1)%NSEG if k=='+' else i,l)
            else: bad=c=='+' and q not in GATE
            if bad: out.append(((x,y),q))
    for p,(i,l) in tag.items():
        if g[p[1]][p[0]]=='.': continue
        for dx,dy in N8:
            q=(p[0]+dx,p[1]+dy)
            if q in tag and g[q[1]][q[0]]!='.' and tag[q][1]==l and tag[q][0]!=i: out.append((p,q))
    return out
def clean(g,tag):
    nib(g)
    for n in range(6):
        b=lint(g,tag)
        if not b: break
        for p,q in b:
            if g[p[1]][p[0]]=='.' or g[q[1]][q[0]]=='.': continue
            z=q if q in tag and p in seam else p
            g[z[1]][z[0]]='.'
    crumbs(g)
def crumbs(g,least=8):
    seen=set()
    for y in range(Hh):
        for x in range(W):
            if g[y][x]=='.' or (x,y) in seen: continue
            c=g[y][x].lower(); st=[(x,y)]; comp={(x,y)}
            while st:
                a,b=st.pop()
                for dx,dy in (N8 if c in 'osl' else N4):
                    q=(a+dx,b+dy)
                    if q not in comp and g[q[1]][q[0]].lower()==c: comp.add(q); st.append(q)
            seen|=comp
            if len(comp)<least:
                for a,b in comp: g[b][a]='.'
def img(g): return Image.fromarray(np.array([[PAL[c] for c in r] for r in g],np.uint8))

def stroke(pts,x,y):
    d=np.full_like(x,1e9)
    for (ax,ay),(bx,by) in zip(pts,pts[1:] if len(pts)>1 else pts):
        vx,vy=bx-ax,by-ay; n=vx*vx+vy*vy
        t=np.clip(((x-ax)*vx+(y-ay)*vy)/n,0,1) if n else 0
        d=np.minimum(d,np.hypot(x-ax-t*vx,y-ay-t*vy))
    return d
def extras(g,lamp,ver=True):
    G=np.array(g); GATE.clear(); free=lambda: G=='.'
    cxs=CX+K*(DN+HW-CY)-3                # diamonds and gates stand upright
    lit=lambda c,i: c.upper() if lamp[i] else c
    gates=[]
    for dx,dy,c,kind,taps,i in ((0,-DR,'s','^',(0,1),0),(DR,0,'o','',(0,1),1),(0,DR,'l','&',(1,2),2)):
        u=Xs-cxs-dx; v=Y-CY-dy
        G[abs(u)+abs(v)<=DR-.45]=lit(c,i)
        gates.append((u,v,kind,taps))
    A=6.6; tapm=[]
    for u,v,kind,taps in gates:
        b=DR+3; w=np.clip(abs(v)/A,0,1); x=u-b
        inside=abs(v)<=A
        if kind=='&':
            back=np.full_like(v,11.); body=inside&(x<=back)&((x>=6)|(((x-6)/6)**2+(v/A)**2<=1))
        else:
            back=12.5-3*(1-w*w); body=inside&(x<=back)&(x>=12.5*(1-np.sqrt(1-w**1.0))*1.0)
        inp=inside&(x>back)&(x<=back+2.6)
        stem=(abs(v)<=1.4)&(u>=DR-1.8)&(x<=2.5)
        near=body|inp|stem                # keep other diamonds a hair away
        fat=near.copy()
        for q in (1,2):
            fat[:,q:]|=near[:,:-q]; fat[:,:-q]|=near[:,q:]; fat[q:]|=near[:-q]; fat[:-q]|=near[q:]
        G[fat&~(abs(u)+abs(v)<=DR-.45)]='.'
        if kind:
            G[stem&~body]='='; G[body]=kind; G[inp]='+'; gi=inp
        else:
            front=body&(x<=back-4.5); gi=(body&~front)|inp
            G[stem|front]='='; G[gi]='+'
        for y,xx in zip(*np.nonzero(gi)): GATE.add((int(xx),int(y)))
        for l,ty in zip(taps,(-3.9,3.9)): tapm.append((l,v-ty,x>back+2.6))
    step=TN+GAP; r=X-XR                  # going down, lane 0 is on the outside (right)
    for l,dy,right in tapm:
        end=(1-l)*step; row=abs(dy)<=1.5
        for j in range(l+1,3):           # beads where the tap crosses the lanes inside its own
            dx=r-(1-j)*step; m=TN/2+.6
            cell=(abs(dx)<=m)&(abs(dy)<=m); bead=cell&(dx*dx+dy*dy<=1.55**2)
            cut=cell&~bead&((abs(abs(dx)-abs(dy))<.3)|((abs(dy)<=1.5)&(abs(dx)<=1.5)&(abs(dx)>abs(dy))))
            G[cut]='.'
            wed=cell&~bead&row&(abs(dx)>abs(dy)+.3); G[wed]=COL[l]
            G[bead]='+'
            for y,x in zip(*np.nonzero(wed)): ori[int(x),int(y)]='h'
        m=row&right&(r<end)&free()&(r>-90)
        for j in range(l+1,3): m&=~(abs(r-(1-j)*step)<=TN/2+.6)
        G[m]=COL[l]
        for y,x in zip(*np.nonzero(m)): ori[int(x),int(y)]='h'
        # the short bits between beads
        for j in range(l+1,3):
            q=abs(r-(1-j)*step); m=row&(q>TN/2)&(q<=TN/2+.6)&free(); G[m]=COL[l]
            for y,x in zip(*np.nonzero(m)): ori[int(x),int(y)]='h'
    if ver:
        c=lit('l',3); T=1.75; base=-HW-5-T; top=-16.5
        ring=[(5*math.copysign(abs(math.cos(a))**.8,math.cos(a)),top/2+top/2*math.copysign(abs(math.sin(a))**.8,math.sin(a))) for a in np.linspace(0,2*math.pi,60)]
        one=[(0,top+3.2),(4,top),(4,0)]; dot=[(0,-.35)]
        x=ZERO-5-2*T-2-9.6; gl=[([(0,-11.5),(4.8,0),(9.6,-11.5)],x,T)]; vx=x
        gl.append((ring,ZERO,T)); x=ZERO+5+T+2
        for ch in '.1.1':
            if ch=='.': gl.append((dot,x+2.1,2.1)); x+=4.2+2
            else: gl.append((one,x+T,T)); x+=4+2*T+2
        last=x-2-T
        ink=np.zeros((Hh,W),bool)
        for pts,gx,t in gl: ink|=stroke(pts,X-gx,Y-base)<=t
        G[ink]=c
        G[(abs(Y-base)<=.5)&(X>vx+4.8)&(X<last)&free()]='+'
        f=(abs(X-ZERO)<=2.3)&(Y<-HW+.6)&(Y>base)&free()
        G[f&(Y>-HW-2.4)]='+'; G[f&(Y<=-HW-2.4)]='='
        for y,xx in zip(*np.nonzero(f)): GATE.add((int(xx),int(y)))
        for dy,ln,b in ((-10.2,48,25),(-6.2,64,30),(-2.2,42,22)):
            y=Y-base-dy; leg=vx+4.8*(Y-base+11.5)/11.5; e=leg-T*1.05; q=e-X
            half=1.45*np.clip((ln-q)/26,0,1)**.55
            m=(q<ln)&(X<leg)&(abs(y)<=half)&free()
            G[m]=lit('s',3); G[m&(q>b)]=lit('o',3); G[m&((q<2.6)|((q>b)&(q<b+2.6)))]='+'
    g=G.tolist(); nib(g); crumbs(g,5); return g
def regions(g):
    lab=[[0]*W for _ in range(Hh)]; info=[None]; 
    for y in range(Hh):
        for x in range(W):
            if g[y][x]=='.' or lab[y][x]: continue
            c=g[y][x].lower(); n=len(info); st=[(x,y)]; lab[y][x]=n; px=[]
            while st:
                p=st.pop(); px.append(p)
                for dx,dy in (N8 if c in 'osl' else N4):
                    a,b=(p[0]+dx)%W,(p[1]+dy)%Hh
                    if not lab[b][a] and g[b][a].lower()==c: lab[b][a]=n; st.append((a,b))
            info.append((c,px))
    return lab,info
def check(g,tag):
    tag={p:t for p,t in tag.items() if g[p[1]][p[0]].lower()==COL[t[1]]}
    lab,info=regions(g); par=list(range(len(info)))
    def f(a):
        while par[a]!=a:a=par[a]
        return a
    adj=defaultdict(set)
    for n,(c,px) in enumerate(info[1:],1):
        for x,y in px:
            for dx,dy in N4:
                m=lab[(y+dy)%Hh][(x+dx)%W]
                if m and m!=n: adj[n].add(m)
    cross=[n for n,(c,_) in enumerate(info[1:],1) if c=='+' and not any(info[m][0] in '=&^' for m in adj[n])]
    ex=set()
    for n in cross:
        for x,y in info[n][1]:
            for dx,dy in ((1,0),(0,1)):
                a,b=(x-dx)%W,(y-dy)%Hh; w=lab[b][a]
                if not w or info[w][0] not in 'osl': continue
                a,b=x,y
                while lab[b][a]==n: a=(a+dx)%W;b=(b+dy)%Hh
                v=lab[b][a]
                if v and info[v][0] in 'osl' and f(v)!=f(w):
                    par[f(v)]=f(w); ex.add((n,info[n][1][0],len(info[n][1]),tag.get(info[w][1][0]),tag.get(info[v][1][0])))
    gr=defaultdict(Counter)
    for p,t in tag.items():
        if g[p[1]][p[0]] in 'oslOSL': gr[f(lab[p[1]][p[0]])][t]+=1
    ok=True
    for n,c in gr.items():
        if len(c)>1: ok=False; print('MERGED',dict(c))
    w=defaultdict(list)
    for n,c in gr.items():
        for t,k in c.items(): w[t].append(k)
    for t,k in w.items():
        if len(k)>1: print('SPLIT',t,sorted(k)); ok=ok and sorted(k)[-2]<3
    for n in ex:
        if n[3]!=n[4] and n[3] and n[4]: print('link',n)
    for n,(c,px) in enumerate(info[1:],1):
        ks={info[m][0] for m in adj[n]}
        if c=='=' and not ks&set('+&^'): print('dead output',px[0],len(px))
    return ok
def seams(g,tag):
    lab,info=regions(g); bad=[]
    f=defaultdict(set)
    for (x,y),(i,l,k) in seam.items():
        if g[y][x]==k: f[i,l,k].add(lab[y][x])
    good=defaultdict(int)
    for n,(c,px) in enumerate(info[1:],1):
        if c!='+': continue
        w=set();o=set()
        for x,y in px:
            for dx,dy in N4:
                q=(x+dx,y+dy);cc=g[q[1]][q[0]]
                if cc=='=': o.add(lab[q[1]][q[0]])
                elif q in tag and cc in 'oslOSL': w.add(tag[q])
        d=set()
        for m in o:
            for x,y in info[m][1]:
                for dx,dy in N4:
                    q=(x+dx,y+dy)
                    if q in tag and g[q[1]][q[0]] in 'oslOSL': d.add(tag[q])
        for i,l in w:
            if ((i+1)%NSEG,l) in d: good[(i+1)%NSEG,l]=1
    return [(i,l,[p for p,v in seam.items() if v[:2]==(i,l)][:1]) for i in range(NSEG) for l in range(3) if not good[i,l]]

HERE=Path(__file__).resolve().parent
def sim(reso,im,n):
    """The board after 0..n-1 steps, as arrays."""
    with tempfile.TemporaryDirectory() as d:
        im.save(d+'/i.png')
        subprocess.run([reso,'-i',d+'/i.png','-o',d+'/o_','-n',str(n)],check=True,capture_output=True)
        return [np.array(Image.open(f).convert('RGB')) for f in sorted(glob.glob(d+'/o_*.png'))]
def diamonds(f):
    cx=CX+K*(DN+HW-CY)-3
    return [int(f[int((CY+dy-Y0)*Z),int((cx+dx-X0)*Z)].max()==255) for dx,dy in ((0,-DR),(DR,0),(0,DR))]
def make(reso,ver):
    """Check the circuit; return one loop of 8 cropped frames, brightest first."""
    g,tag=build(); g=extras(g,(0,0,0,0),ver)
    assert check(g,tag),'lanes leak or are broken'
    assert not seams(g,tag),'a stage passes no signal'
    f0=np.array(img(g)); fr=sim(reso,img(g),24); off=0 if (fr[0]==f0).all() else 1
    for k,f in enumerate(fr):            # every lane is a pure shift register
        for (x,y),(seg,l) in tag.items():
            if g[y][x].lower()==COL[l]: assert tuple(f[y,x])==PAL[COL[l].upper() if on(seg,l,k+off) else COL[l]],(k,x,y)
    assert (fr[-1]==fr[-9]).all(),'does not loop in 8 steps'
    sg=next(t[0] for p,t in tag.items() if abs(X[p[1],p[0]]-XR)<1 and abs(Y[p[1],p[0]]-CY)<1)
    fr=fr[16-off:24-off]
    for j in range(1,8):                 # each diamond follows its gate, a step later
        a,b,c=[on(sg,l,15+j) for l in range(3)]
        assert diamonds(fr[j])==[int(a!=b),int(a or b),int(b and c)],j
    k=max(range(8),key=lambda i:int((fr[i].max(axis=2)==255).sum())); fr=fr[k:]+fr[:k]
    ys,xs=np.where(np.max(fr,axis=0).max(axis=2)>0); m=12
    y0,y1,x0,x1=ys.min(),ys.max()+1,xs.min(),xs.max()+1
    return [np.pad(f[y0:y1,x0:x1],((m,m),(m,m),(0,0))) for f in fr]
def main():
    a=[x for x in sys.argv[1:] if x!='--check']; reso=a[0] if a else str(HERE.parent/'target/release/reso')
    for name,ver in (('reso_logo_new_v0.1.1',True),('reso_logo_new',False)):
        fr=make(reso,ver); f=fr[0]
        im=Image.fromarray(np.dstack([f,np.where(f.max(axis=2)>0,255,0).astype(np.uint8)]))
        re=sim(reso,im,16); o=0 if (re[0]==f).all() else 1
        assert all((x==fr[(i+o)%8]).all() for i,x in enumerate(re)),'the cropped file runs differently'
        if '--check' in sys.argv: print(name,'ok'); continue
        p=HERE/(name+'.png'); im.save(p)
        subprocess.run([reso,'-i',p,'--gif',HERE/(name+'.gif'),'--gif-scale','2','--gif-delay','90','-n','7'],check=True)
        print(name,im.size,'written')
if __name__=='__main__': main()
