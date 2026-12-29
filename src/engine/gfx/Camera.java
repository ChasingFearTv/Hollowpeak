package engine.gfx;
/** View position in world units and angles in radians. Yaw 0 looks towards -z; turning right and looking up are positive. */
public final class Camera {
    public double x, y = 80, z, yaw, pitch, roll, fov = Math.toRadians(68);
    public double fx() { return Math.sin(yaw) * Math.cos(pitch); } public double fy() { return Math.sin(pitch); } public double fz() { return -Math.cos(yaw) * Math.cos(pitch); }
}
