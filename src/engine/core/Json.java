package engine.core;

import java.util.*;

/** Reads JSON into maps, lists, strings, doubles, booleans and null. */
public final class Json {
    private final String s; private int i; private Json(String s) { this.s = s; }
    public static Object read(String text) { Json j = new Json(text); Object o = j.value(); return o; }
    @SuppressWarnings("unchecked") public static Map<String, Object> map(Object o) { return o instanceof Map ? (Map<String, Object>) o : Map.of(); } @SuppressWarnings("unchecked") public static List<Object> list(Object o) { return o instanceof List ? (List<Object>) o : List.of(); }
    public static double num(Object o, double or) { return o instanceof Double d ? d : or; } public static int in(Object o, int or) { return o instanceof Double d ? (int) (double) d : or; }
    private char next() { while (i < s.length() && s.charAt(i) <= ' ') i++; if (i >= s.length()) throw new IllegalArgumentException("JSON ends too early"); return s.charAt(i); }
    private Object value() {
        char c = next(); switch (c) {
            case '{' -> { i++; Map<String, Object> m = new LinkedHashMap<>(); while (next() != '}') { if (s.charAt(i) == ',') { i++; next(); } String k = text(); if (next() != ':') throw new IllegalArgumentException("JSON: no : at " + i); i++; m.put(k, value()); } i++; return m; }
            case '[' -> { i++; List<Object> l = new ArrayList<>(); while (next() != ']') { if (s.charAt(i) == ',') { i++; next(); } l.add(value()); } i++; return l; }
            case '"' -> { return text(); } case 't' -> { i += 4; return true; } case 'f' -> { i += 5; return false; } case 'n' -> { i += 4; return null; }
            default -> { int a = i; while (i < s.length() && "+-.eE0123456789".indexOf(s.charAt(i)) >= 0) i++; if (a == i) throw new IllegalArgumentException("JSON: " + c + " at " + i); return Double.parseDouble(s.substring(a, i)); }
        }
    }
    private String text() { if (next() != '"') throw new IllegalArgumentException("JSON: no text at " + i); i++; StringBuilder b = new StringBuilder(); while (s.charAt(i) != '"') { char c = s.charAt(i++); if (c == '\\') { c = s.charAt(i++); switch (c) { case 'n' -> c = '\n'; case 't' -> c = '\t'; case 'r' -> c = '\r'; case 'b' -> c = '\b'; case 'f' -> c = '\f'; case 'u' -> { c = (char) Integer.parseInt(s.substring(i, i + 4), 16); i += 4; } default -> { } } } b.append(c); } i++; return b.toString(); }
}
