package hp;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.ZipFile;
import engine.audio.Qoa;

public class Effects {
 public static void main(String[] args)throws Exception{
  Path target=Path.of("native/target");
  try(var jar=new ZipFile("lib/lwjgl-openal-3.4.1-natives-windows.jar");
      var in=jar.getInputStream(jar.getEntry("windows/x64/org/lwjgl/openal/OpenAL.dll"))){
   Files.copy(in,target.resolve("OpenAL.dll"),StandardCopyOption.REPLACE_EXISTING);
  }
  var names=new TreeSet<>(List.of("step_water","jump_m","jump_f","wake","hammer","splash","chest","click","swing","bigswing","hit","break","eat","pickup","place","place_wood","break_wood","grukhurt","sheep","bear","door","door_open","tree","fall","dig_leaf"));
  for(int i=0;i<256;i++){names.add(Harvest.stepSound(i,false));names.add(Harvest.digSound(i));}
  try(var o=new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(target.resolve("effects.hp1"))))){
   o.writeBytes("HPEF");
   for(int i=0;i<256;i++){o.writeUTF(Harvest.stepSound(i,false));o.writeUTF(Harvest.digSound(i));}
   try(var files=Files.list(Path.of("res/sounds"))){
    for(var p:files.sorted().toList()){
     String file=p.getFileName().toString(),key=file.split("\\.")[0];
     if(!file.endsWith(".qoa")||!names.contains(key))continue;
     var q=Qoa.open(Files.readAllBytes(p));short[] samples=q.all();
     o.writeUTF(key);o.writeInt(q.rate);o.writeInt(q.samples);
     for(int i=0;i<samples.length;i+=q.channels)o.writeShort(Short.reverseBytes(q.channels==1?samples[i]:(short)((samples[i]+samples[i+1])/2)));
    }
   }
  }
 }
}
