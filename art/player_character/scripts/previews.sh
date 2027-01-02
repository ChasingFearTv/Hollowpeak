#!/usr/bin/env bash
# Renders every picture of previews/ and lays them out as sheets: previews.sh <folder for temporary files> <folder with the fitted samples of samples.sh> [folder for the sheets]
set -e; cd "$(dirname "$0")"; P="${1:?folder for temporary files}"; F="$(cygpath -m "${2:?folder of samples.sh}")"; O="${3:-../previews}"; mkdir -p "$P"; export SIZE=.6 PYTHONDONTWRITEBYTECODE=1
L=(both:front both:back)
for w in male female; do for v in front three_quarter side back face hand palm foot; do L+=($w:$v); done; for v in front back; do L+=($w:$v:masks); done
 L+=($w:pose:Idle_Relaxed@0 $w:pose:Idle_Ready@0 $w:pose_side:Run_Stride@0 $w:pose_side:Run_Stride@6 $w:pose:Crouch_Idle@0 $w:pose_side:Sneak_Walk@0 $w:pose:Jump_Airborne@9 $w:pose_jump:Jump_Airborne_RM@19 $w:pose:Jump_Airborne@32 $w:pose_left:Swing_Reach@7 $w:pose_left:Swing_Reach@13)
 for h in Grip TwoHanded Polearm Staff PalmUp; do L+=($w:pose_left:Idle_Relaxed+Hold_$h@0 $w:eyes:1P_Hold_$h@0); done; L+=($w:pose_left:Run_Stride+Hold_Grip@6 $w:pose_front:Run_Stride+Hold_Grip@6)
 L+=($w:eyes:1P_Idle@0 $w:eyes:1P_Combat_Ready@0 $w:eyes:1P_Reach_Swing@10 $w:look_down:Idle_Relaxed@0 $w:look_down:1P_Idle@0); done
bash shots.sh "$P/body" "${L[@]}"; bash shots.sh "$P/wire" male:front:wire female:front:wire male:back:wire female:back:wire
L=(); for w in male female; do for v in front three_quarter side back; do L+=($w:$v); done; L+=($w:pose:Idle_Ready@0 $w:pose_side:Run_Stride@0 $w:pose_side:Run_Stride@6 $w:pose:Crouch_Idle@0 $w:pose:Jump_Airborne@9 $w:pose_left:Swing_Reach@13 $w:skirt:Jump_Airborne@8 $w:crouch:Crouch_Idle@0 $w:look_down:Idle_Relaxed@0); done
GEAR="$F/tunic_fitted.blend;$F/helmet_fitted.blend;$F/buckle_fitted.blend" bash shots.sh "$P/gear" "${L[@]}"
python preview_sheets.py "$P" "$O"
