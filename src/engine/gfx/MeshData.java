package engine.gfx;

/** Finished geometry for one static scene object, ready to be copied to the GPU. */
public final class MeshData {
    /** Vertices, indices (solid, cut-out, water), grass tufts and leaf cards in the packed formats of MeshWriter. */
    public int[] v, i, g, l;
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
