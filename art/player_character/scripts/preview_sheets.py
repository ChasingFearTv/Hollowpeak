"""Lays the pictures of beauty.py out as labelled sheets: python preview_sheets.py <folder with body/, wire/ and gear/> <folder for the sheets>      (Python with Pillow, called by previews.sh)"""
import os,sys
from PIL import Image,ImageDraw,ImageFont
P=sys.argv[1]; O=sys.argv[2]; os.makedirs(O,exist_ok=True); F=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',22); T=ImageFont.truetype('C:/Windows/Fonts/seguisb.ttf',34)
def g(k,d='body'): return Image.open('%s/%s/%s.png'%(P,d,k)).convert('RGB')
def sheet(name,title,rows,h,crop=0):
    R=[]
    for row in rows:
        ims=[]
        for (k,cap,*d) in row:
            i=g(k,*d)
            if crop: c=int(i.width*crop); i=i.crop((c,0,i.width-c,i.height))
            i=i.resize((round(i.width*h/i.height),h),Image.LANCZOS); ims.append((i,cap))
        R.append(ims)
    W=max(sum(i.width+8 for i,_ in r) for r in R)+8; H=60+len(R)*(h+40); M=Image.new('RGB',(W,H),(246,246,244)); D=ImageDraw.Draw(M); D.text((14,8),title,font=T,fill=(40,34,30)); y=60
    for r in R:
        x=8
        for i,c in r: M.paste(i,(x,y)); D.text((x+6,y+h+4),c,font=F,fill=(60,52,46)); x+=i.width+8
        y+=h+40
    M.save('%s/%s.webp'%(O,name),quality=90,method=6); print(name,M.size)
B=('male','female'); N=dict(male='man',female='woman')
sheet('01_bodies','T-pose: front, three-quarter, side, back',[[('%s_%s'%(w,v),'%s, %s'%(N[w],v.replace('_','-'))) for v in ('front','three_quarter','side','back')] for w in B],620)
sheet('02_side_by_side','Man and woman side by side (one mesh, Body_Female 0 and 1)',[[('both_front','front'),],[('both_back','back')]],640)
sheet('03_wire_and_regions','Wireframe (LOD1) and the six regions that can be hidden',[[('%s_front_wire'%w,N[w]+', wireframe','wire'),('%s_back_wire'%w,'back','wire'),('%s_front_masks'%w,N[w]+', regions'),('%s_back_masks'%w,'back')] for w in B],640)
sheet('04_details','Face, hand, palm, foot',[[('%s_%s'%(w,v),'%s, %s'%(N[w],v)) for v in ('face','hand','palm','foot')] for w in B],460)
p=[('pose_Idle_Relaxed_0','Idle_Relaxed'),('pose_Idle_Ready_0','Idle_Ready'),('pose_side_Run_Stride_0','Run_Stride 0'),('pose_side_Run_Stride_6','Run_Stride 6'),('pose_Crouch_Idle_0','Crouch_Idle'),('pose_side_Sneak_Walk_0','Sneak_Walk')]
q=[('pose_Jump_Airborne_9','Jump 9'),('pose_jump_Jump_Airborne_RM_19','Jump 19'),('pose_Jump_Airborne_32','Jump 32'),('pose_left_Swing_Reach_7','Swing_Reach 7'),('pose_left_Swing_Reach_13','Swing_Reach 13')]
for n,w in zip(('05','06'),B): sheet(n+'_poses_'+w,'Third person, '+N[w],[[(w+'_'+k,c) for k,c in r] for r in (p,q)],500,.08)
H=('Grip','TwoHanded','Polearm','Staff','PalmUp')
sheet('07_holds_third_person','The five holds in third person (layered over Idle_Relaxed)',[[('%s_pose_left_Idle_Relaxed+Hold_%s_0'%(w,h),'%s, Hold_%s'%(N[w],h)) for h in H]+[(w+'_pose_front_Run_Stride+Hold_Grip_6',N[w]+', Hold_Grip over the run')] for w in B],560,.14)
sheet('08_holds_first_person','The five holds in first person',[[('%s_eyes_1P_Hold_%s_0'%(w,h),'%s, 1P_Hold_%s'%(N[w],h)) for h in hh] for w in B for hh in (H[:3],H[3:])],400)
sheet('09_first_person','First person, empty hands and looking down',[[('%s_eyes_%s'%(w,k),'%s, %s'%(N[w],k.rsplit('_',1)[0])) for k in ('1P_Idle_0','1P_Combat_Ready_0','1P_Reach_Swing_10')] for w in B]+[[('%s_look_down_%s_0'%(w,k),'%s, looking down, %s'%(N[w],k)) for w in B for k in ('Idle_Relaxed',)]+[('male_look_down_1P_Idle_0','man, looking down, 1P_Idle')]],380)
G=lambda w,l:[('%s_%s'%(w,k),c,'gear') for k,c in l]
sheet('10_fitted_gear','Auto-fit: tunic (soft), helmet and buckle (rigid)',[G(w,[('front',N[w]+', front'),('three_quarter','three-quarter'),('side','side'),('back','back')]) for w in B],600)
sheet('11_fitted_gear_moving','Auto-fit in motion',[G(w,[('pose_Idle_Ready_0',N[w]+', Idle_Ready'),('pose_side_Run_Stride_0','Run 0'),('pose_side_Run_Stride_6','Run 6'),('pose_Crouch_Idle_0','Crouch'),('pose_Jump_Airborne_9','Jump 9'),('pose_left_Swing_Reach_13','Swing 13')]) for w in B],480,.14)
sheet('12_fitted_gear_hips','Auto-fit: the worst bend at the hips, and looking down',[G(w,[('skirt_Jump_Airborne_8',N[w]+', Jump 8'),('crouch_Crouch_Idle_0','Crouch')])+[('%s_look_down_Idle_Relaxed_0'%w,'looking down','gear')] for w in B],560)
