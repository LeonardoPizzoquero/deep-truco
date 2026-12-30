"""Reads the log of `deep-truco play` and answers the questions of docs/RULE.md. Usage: python answers.py LOG..."""
import sys, collections
def load(f):
    r=[]
    for l in open(f):
        a=l.rstrip("\n").split("\t"); r.append((tuple(map(int,a[0].split(","))),*map(int,a[1:6]),list(map(int,a[6:11]))))
    return r
# With a Q turned (class 4), the wild card is the J.
NAMES={0:"4",1:"5",2:"6",3:"7",4:"Q",5:"K",6:"A",7:"2",8:"3",9:"wild diamonds",10:"wild spades",11:"wild hearts",12:"wild clubs"}
name=lambda h:" ".join(NAMES[x] for x in h)
def kind(h):
    m=sum(x>8 for x in h); t=sum(x==8 for x in h); hi=sum(x in(6,7) for x in h)
    return "two wild cards" if m>1 else "a wild card and a 3" if m and t else "a wild card" if m else "two 3s" if t>1 else "a 3" if t else "an A or a 2" if hi else "nothing above K"
def pct(a,b): return f"{100*a/b:5.1f}%" if b else "   - "
if __name__=="__main__":
    for f in sys.argv[1:]:
        L=load(f); print("=====",f)
        for rnd in (1,2,3):
            for first in ((3,) if rnd==1 else (1,0,2)):
                for asked in (0,1):
                    g=collections.defaultdict(lambda:[0]*5)
                    for h,r,st,fi,q,op,n in L:
                        if r==rnd and fi==first and q==asked and (st==1): 
                            for i in range(5): g[kind(h)][i]+=n[i]; g["TOTAL"][i]+=n[i]
                    if not g: continue
                    print(f"-- round {rnd}, first round {dict([(3,'open'),(1,'won'),(0,'lost'),(2,'tied')])[first]}, {'answering truco' if asked else 'free to call'}")
                    for k in ["nothing above K","an A or a 2","a 3","two 3s","a wild card","a wild card and a 3","two wild cards","TOTAL"]:
                        n=g.get(k); 
                        if not n: continue
                        t=sum(n); print(f"   {k:20} n={t:9}  "+(f"accepts {pct(n[3],t)}  folds {pct(n[4],t)}  raises {pct(n[2],t)}" if asked else f"calls {pct(n[2],t)}  card {pct(n[0],t)}  face down {pct(n[1],t)}"))
