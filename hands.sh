#!/bin/sh
# ./hands.sh: hands close up in every shape, and gestures of whole people; pictures in shots/s_hand*.png, s_gest*.png (see test/Studio.java)
cd "$(dirname "$0")"; mkdir -p shots; up="r=-.30/1.30/.30_rf=0/1/.1"; A=""
row() { n=$1; cam=$2; shift 2; L=""; i=0; c=$#; for p in "$@"; do x=$(awk "BEGIN{print ($i-($c-1)/2)*${GAP:-.26}}"); L="$L;${M:-hero}@$x,0,${YAW:-0},$p"; i=$((i+1)); done; A="$A $n=$cam$L"; }
GAP=.60; row handA -.30,1.40,1.55,0,-1,40 "ch:${up}_rp=0/0/1_rs=open" "ch:${up}_rp=0/0/1_rs=relax" "ch:${up}_rp=0/0/1_rs=fist" "ch:${up}_rp=0/0/1_rs=point"
row handB -.30,1.40,1.55,0,-1,40 "ch:${up}_rp=0/0/-1_rs=open" "ch:${up}_rp=0/0/-1_rs=claw" "ch:${up}_rp=1/0/0_rs=fist" "ch:${up}_rp=1/0/0_rs=pinch"
GAP=.95; row gestA 0,1.15,4.6,0,-2,34 gest:WAVE,.50 gest:WAVE,.74 gest:GREET,.4 gest:THINK,.6 gest:POINT,.6
row gestB 0,1.15,4.6,0,-2,34 gest:GIGGLE,.3 gest:GASP,.3 gest:SHRUG,.4 gest:CLAP,.52 gest:CHEER,.4
row gestC 0,1.15,4.6,0,-2,34 gest:CRY,.4 gest:EXPLAIN,1.1 gest:ADMIRE,.4 gest:SHY,.4 gest:WARM,1.4
row gestD 0,1.15,4.6,0,-2,34 rest walk:1.4,.3 walk:6,.3 gest:LAUGH,.3 gest:BOW,.6
A="$A handG=-.25,1.08,1.3,0,-3,40;hero@-.45,0,25,Wayfarer:-1;hero@.45,0,25,Brawler:-1 handH=0,1.10,1.7,0,-3,40;hero@-.5,0,30,Colossus:-1;hero@.5,0,60,Marksman:-1"
M=folk0; row gestF 0,.95,4.2,0,-2,30 gest:WAVE,.74 gest:TALK,.4 gest:THINK,.6 gest:CLAP,.52 rest
T=${T:-90} ./run-test.sh -Dw=${W:-1600} -Dh=${H:-800} Studio $A 2>&1 | grep -v ok
