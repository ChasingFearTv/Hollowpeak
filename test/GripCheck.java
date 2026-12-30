package hp;

import engine.anim.Models;
import engine.anim.Relief;
import engine.gfx.Bodies;
import engine.gfx.Gpu;
import engine.gfx.Pictures;
import java.nio.file.Path;
import org.lwjgl.system.MemoryUtil;

/** Run on the release assets, before upload can discard the vertex buffers. */
public final class GripCheck {
    private static void check(boolean ok,String message) {
        if(!ok) throw new AssertionError(message);
    }

    private static void inspect(String name, Items.Tool t, Bodies.Mesh mesh, boolean far) {
        double limit=t.type==Items.Type.RAPIER?.032:.13;
        var grip=Grips.section(mesh,0,limit);
        check(grip!=null && grip.radius()>=.007 && grip.radius()<=(far?.018:.016)
                && Math.hypot(grip.x(),grip.y())<.004, name+" palm "+grip);
        if(t.type.gun()) return; // The stocks slope back behind the trigger.
        for(double z:new double[]{-.035,.035}) {
            var edge=Grips.section(mesh,z,limit);
            check(edge!=null && edge.radius()>=.006 && edge.radius()<.023
                    && Math.hypot(edge.x(),edge.y())<.012, name+" at "+z+" "+edge);
        }
        if(t.type.kind.two) {
            var support=Grips.section(mesh,Grips.support(t),.12);
            check(support!=null && support.radius()>.006 && support.radius()<.033
                    && Math.hypot(support.x(),support.y())<.024, name+" support "+support);
        }
    }

    private static void bow(Bodies.Mesh mesh) {
        // Bow grips run along Y. Sample the wrap inside the limbs, away from the string.
        double radius=0;
        for(int i=0;i<mesh.v.length;i+=Bodies.VERT) {
            double x=Float.intBitsToFloat(mesh.v[i]), y=Float.intBitsToFloat(mesh.v[i+1]);
            double z=Float.intBitsToFloat(mesh.v[i+2]);
            if(Math.abs(y)<.04 && Math.abs(z)<.07) radius=Math.max(radius,Math.hypot(x,z));
        }
        check(Math.abs(radius-Bow.GRIP)<.001,"bow wrap "+radius);
    }

    public static void main(String[] args) throws Exception {
        if(args.length==1) engine.core.Store.in(Path.of(args[0]));
        Relief.load(Gpu.res.resolve("gear"));
        var sheets=Models.load(Pictures.dir.resolve("models"),0);
        try {
            Gear gear=new Gear(null);
            int count=0, imported=0;
            for(Items.Type type:Items.Type.values()) {
                for(int head=0;head<Items.HEADS.length;head++) {
                    var tool=new Items.Tool(type,head,2,0);
                    var l=gear.tool(tool);
                    String name=type+" "+tool.name;
                    if(head==3 && Models.has(type.label)) check(l.own,name+" missing model");
                    inspect(name,tool,l.mesh,false);
                    if(l.far!=null) inspect(name+" far",tool,l.far,true);
                    if(type.gun()) check(l.muzzleZ>.1 && Double.isFinite(l.muzzleY),name+" muzzle");
                    if(l.own) imported++;
                    count++;
                }
            }
            for(int i=0;i<=Bow.FRAMES;i++) bow(gear.bow(i).mesh);
            check(imported>0,"missing imported models");
            System.out.println(count+" tool variants, "+imported+" imported, "+(Bow.FRAMES+1)+" bow poses checked");
        } finally {
            sheets.forEach(MemoryUtil::memFree);
        }
    }
}
