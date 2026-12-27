// Runs the player of a SAP file (Atari 8-bit) and prints POKEY registers of every frame.
// pokey file.sap song seconds
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef unsigned char u8; typedef unsigned short u16;
static u8 m[65536], reg[16], A, X, Y, S, N, V, D, I, Z, C; static u16 pc; static long cyc; static int bad;
static unsigned rnd = 0x1ffff;
static u8 rd(u16 a) {
  if ((a & 0xff00) == 0xd200) { if ((a & 15) == 10) { rnd = rnd * 1103515245u + 12345u; return rnd >> 16; } return 0xff; }
  if (a == 0xd40b) return (cyc / 114) % 312 / 2;
  if (a == 0xd014) return 1;
  return m[a]; }
static void wr(u16 a, u8 v) { if ((a & 0xff00) == 0xd200) { if (!(a & 16)) reg[a & 15] = v; return; } m[a] = v; }
#define NZ(v) (N = (v) >> 7, Z = !(v))
static u8 f8(void) { return rd(pc++); } static u16 f16(void) { u8 l = f8(); return l | f8() << 8; }
static u16 zp16(u8 z) { return m[z] | m[(u8)(z + 1)] << 8; }
static void push(u8 v) { m[256 + S--] = v; } static u8 pop(void) { return m[256 + ++S]; }
static void adc(u8 v) { if (D) { int l = (A & 15) + (v & 15) + C, h = (A >> 4) + (v >> 4); if (l > 9) { l += 6; h++; } Z = !(u8)(A + v + C); N = (h & 8) > 0; V = (~(A ^ v) & (A ^ (h << 4)) & 128) > 0; if (h > 9) h += 6; C = h > 15; A = (h << 4) | (l & 15); }
  else { int r = A + v + C; V = (~(A ^ v) & (A ^ r) & 128) > 0; C = r > 255; A = r; NZ(A); } }
static void sbc(u8 v) { if (D) { int c = C, r = A - v - !c, l = (A & 15) - (v & 15) - !c, h = (A >> 4) - (v >> 4); if (l < 0) { l -= 6; h--; } if (h < 0) h -= 6; V = ((A ^ v) & (A ^ r) & 128) > 0; C = r >= 0; NZ((u8)r); A = (h << 4) | (l & 15); } else adc(~v); }
static void cmp(u8 r, u8 v) { C = r >= v; NZ((u8)(r - v)); }
static u8 shift(int k, u8 v) { u8 c = C; switch (k) { case 0: C = v >> 7; v <<= 1; break; case 1: C = v >> 7; v = v << 1 | c; break; case 2: C = v & 1; v >>= 1; break; case 3: C = v & 1; v = v >> 1 | c << 7; } NZ(v); return v; }
static u8 P(void) { return N << 7 | V << 6 | 0x30 | D << 3 | I << 2 | Z << 1 | C; } static void setP(u8 p) { N = p >> 7; V = p >> 6 & 1; D = p >> 3 & 1; I = p >> 2 & 1; Z = p >> 1 & 1; C = p & 1; }
static void alu(int k, u16 a) { switch (k) { case 0: A |= rd(a); NZ(A); break; case 1: A &= rd(a); NZ(A); break; case 2: A ^= rd(a); NZ(A); break; case 3: adc(rd(a)); break; case 4: wr(a, A); break; case 5: A = rd(a); NZ(A); break; case 6: cmp(A, rd(a)); break; case 7: sbc(rd(a)); } }
static void step(void) {
  u8 o = f8(); cyc += 4; int k = o >> 5, b = o >> 2 & 7; u16 a; u8 v;
  switch (o) {
    case 0x00: { u16 r = pc + 1; push(r >> 8); push(r); push(P()); I = 1; pc = m[0xfffe] | m[0xffff] << 8; return; }
    case 0x20: a = f16(); pc--; push(pc >> 8); push(pc); pc = a; return;
    case 0x40: setP(pop()); pc = pop(); pc |= pop() << 8; return;
    case 0x60: pc = pop(); pc |= pop() << 8; pc++; return;
    case 0x4c: pc = f16(); return; case 0x6c: a = f16(); pc = rd(a) | rd((a & 0xff00) | (u8)(a + 1)) << 8; return;
    case 0x08: push(P()); return; case 0x28: setP(pop()); return; case 0x48: push(A); return; case 0x68: A = pop(); NZ(A); return;
    case 0x88: Y--; NZ(Y); return; case 0xa8: Y = A; NZ(Y); return; case 0xc8: Y++; NZ(Y); return; case 0xe8: X++; NZ(X); return;
    case 0x18: C = 0; return; case 0x38: C = 1; return; case 0x58: I = 0; return; case 0x78: I = 1; return; case 0x98: A = Y; NZ(A); return; case 0xb8: V = 0; return; case 0xd8: D = 0; return; case 0xf8: D = 1; return;
    case 0x8a: A = X; NZ(A); return; case 0x9a: S = X; return; case 0xaa: X = A; NZ(X); return; case 0xba: X = S; NZ(X); return; case 0xca: X--; NZ(X); return; case 0xea: return;
    case 0x24: v = rd(f8()); goto bit; case 0x2c: v = rd(f16()); bit: N = v >> 7; V = v >> 6 & 1; Z = !(A & v); return;
    case 0xa0: Y = f8(); NZ(Y); return; case 0xa2: X = f8(); NZ(X); return; case 0xc0: cmp(Y, f8()); return; case 0xe0: cmp(X, f8()); return; }
  if ((o & 31) == 16) { signed char r = f8(); u8 fl[4] = {N, V, C, Z}; if (fl[o >> 6] == (o >> 5 & 1)) pc += r; return; }
  int cc = o & 3;
  if (cc == 1) { switch (b) { case 0: a = zp16(f8() + X); break; case 1: a = f8(); break; case 2: a = pc++; break; case 3: a = f16(); break; case 4: a = zp16(f8()) + Y; break; case 5: a = (u8)(f8() + X); break; case 6: a = f16() + Y; break; default: a = f16() + X; } alu(k, a); return; }
  u8 i = (cc == 2 && (k == 4 || k == 5)) ? Y : X;
  if (cc == 2 && b == 2 && k < 4) { A = shift(k, A); return; }
  switch (b) { case 1: a = f8(); break; case 3: a = f16(); break; case 5: a = (u8)(f8() + i); break; case 7: a = f16() + i; break; default: bad++; return; }
  if (cc == 0) { switch (k) { case 4: wr(a, Y); return; case 5: Y = rd(a); NZ(Y); return; case 6: cmp(Y, rd(a)); return; case 7: cmp(X, rd(a)); return; } return; }
  if (cc == 2) { switch (k) { case 4: wr(a, X); return; case 5: X = rd(a); NZ(X); return; case 6: v = rd(a) - 1; wr(a, v); NZ(v); return; case 7: v = rd(a) + 1; wr(a, v); NZ(v); return; default: wr(a, shift(k, rd(a))); return; } }
  bad++; }
static void call(u16 a, u8 ra, u8 rx, u8 ry) { A = ra; X = rx; Y = ry; S = 0xfd; m[0x1fe] = 0xfe; m[0x1ff] = 0xff; D = 0; pc = a; for (long n = 0; pc != 0xffff && n < 300000; n++) step(); }
int main(int c, char **v) {
  static u8 f[200000]; FILE *h = fopen(v[1], "rb"); long n = fread(f, 1, sizeof f, h), i = 0; int song = atoi(v[2]), type = 'B', ini = 0, pl = 0, mus = 0;
  while (f[i] != 0xff) { char l[256]; int k = 0; while (f[i] != 10) { if (k < 255 && f[i] != 13) l[k++] = f[i]; i++; } i++; l[k] = 0;
    if (!strncmp(l, "TYPE ", 5)) type = l[5]; sscanf(l, "INIT %x", &ini); sscanf(l, "PLAYER %x", &pl); sscanf(l, "MUSIC %x", &mus); }
  while (i + 4 <= n) { int s = f[i] | f[i + 1] << 8; i += 2; if (s == 0xffff) continue; int e = f[i] | f[i + 1] << 8; i += 2; while (s <= e && i < n) m[s++] = f[i++]; }
  m[0xfffe] = 0; m[0xffff] = 0xff; m[0xff00] = 0x40;
  if (type == 'C') { call(pl + 3, 0x70, mus, mus >> 8); call(pl + 3, 0, song, 0); pl += 6; } else {
    // Some headers (Zybex) skip PHP and SEI, but not PLP at the end
    if (m[ini - 2] == 0x08 && m[ini - 1] == 0x78) ini -= 2;
    call(ini, song, 0, 0); }
  for (int t = 0; t < atoi(v[3]) * 50; t++) { cyc = t * 35568L; call(pl, 0, 0, 0); for (int r = 0; r < 9; r++) printf("%d ", reg[r]); puts(""); }
  if (bad) fprintf(stderr, "nieznane rozkazy: %d\n", bad); }
