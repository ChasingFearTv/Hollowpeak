package engine.gfx;

/** Finished geometry for one static scene object, ready to be copied to the GPU. */
public final class MeshData {
    /** Vertices, indices (solid, cut-out, water), grass tufts and leaf cards in the packed formats of MeshWriter. */
    public int[] v, i, g, l;
    /** The same four lists outside Java's memory, used instead when it is there. They only have to last until the mesh is uploaded. */
    public java.nio.IntBuffer[] raw;
    int size(int k) { return raw != null ? raw[k].capacity() : (k == 0 ? v : k == 1 ? i : k == 2 ? g : l).length; }
    public int nv, nSolid, nCut, nWater, ng, nl;
    /** Solid triangles that no daylight reaches, such as caves, as a mesh of their own, or null. Only needed near the camera; an object made of it is drawn only when in sight and casts no sun shadow. */
    public MeshData deep;
    /** Is this such a part? */
    public boolean dark;
    /** Heights that everything lies between. */
    public float y0, y1;
    /** Faces that let light through, and those of them that stand in water. */
    public int glass, wetGlass;
    public int ref, version;
    /** Optional light volume: sky << 12 | warm << 8 | cool << 4 | open. */
    public short[] light;
}
