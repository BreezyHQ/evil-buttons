"use client";

import { useEffect, useRef, useState } from "react";
import { useAppTheme } from "@/hooks/use-app-theme";

/**
 * Hero background: blue flame smoke rising from the bottom of the screen,
 * on 4px square pixels. A domain-warped fbm flows upward like heat and ridged
 * noise draws bright filaments through it. Dark mode shades each pixel from a
 * smooth blue ramp; light mode ordered-dithers it (4x4 Bayer) into a few
 * blues. Either way it stays boxy like the type and the pixel-flame logo. Its top edge curves high, low, high: tall at the screen
 * edges, thinning out below the hero buttons in the middle.
 *
 * The canvas renders at a quarter of the CSS resolution and is upscaled with
 * image-rendering: pixelated, so each dither pixel is a crisp 4x4 CSS block (and the
 * GPU shades a sixteenth of the pixels). WebGL2, one full-screen
 * triangle. Pauses off-screen and in hidden tabs, draws one still frame under
 * prefers-reduced-motion, and renders nothing if WebGL2 is unavailable.
 */

const VERTEX = `#version 300 es
in vec2 a_pos;
void main() { gl_Position = vec4(a_pos, 0.0, 1.0); }`;

const FRAGMENT = `#version 300 es
precision highp float;
uniform vec2 u_res;
uniform float u_time;
uniform float u_dark;
out vec4 outColor;

float hash(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
    mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
    u.y
  );
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  for (int k = 0; k < 5; k++) {
    v += a * noise(p);
    p = p * 2.03 + vec2(17.0, 9.0);
    a *= 0.5;
  }
  return v;
}

const float BAYER[16] = float[16](
  0.0, 8.0, 2.0, 10.0,
  12.0, 4.0, 14.0, 6.0,
  3.0, 11.0, 1.0, 9.0,
  15.0, 7.0, 13.0, 5.0
);

float bayer(vec2 px) {
  int x = int(mod(px.x, 4.0));
  int y = int(mod(px.y, 4.0));
  return (BAYER[x + y * 4] + 0.5) / 16.0;
}

void main() {
  vec2 px = floor(gl_FragCoord.xy);
  vec2 uv = px / u_res;              // 0..1, y up
  float aspect = u_res.x / u_res.y;
  vec2 p = vec2(uv.x * aspect, uv.y) * 2.4;
  float t = u_time;

  // Sampling the noise further down over time makes the smoke rise.
  vec2 rise = vec2(0.0, -t * 0.07);
  vec2 q = vec2(
    fbm(p * 1.1 + rise + vec2(t * 0.015, 0.0)),
    fbm(p * 1.1 + rise * 1.3 + vec2(4.1, 1.7))
  );
  float n = fbm(p + q * 1.9 + rise);

  // Ridged noise: thin bright filaments where the flow folds over.
  float ridge = 1.0 - abs(n * 2.0 - 1.0);
  ridge = pow(ridge, 7.0);

  // Dense at the bottom, with a ragged top edge from the warp that curves
  // high, low, high: it climbs the screen edges and dips under the hero
  // copy in the middle.
  float side = pow(abs(uv.x * 2.0 - 1.0), 1.5);
  float top = mix(0.2, 1.15, side);
  float h = uv.y + (q.x - 0.5) * 0.16;
  // Solid below the curve, fading over a short band so the U reads clearly.
  float density = 1.0 - smoothstep(top - 0.3, top, h);

  // Muted body smoke; the brightest tones only where the filaments run.
  float body = clamp(n * 0.62 * density * 1.2 - 0.1, 0.0, 0.62);
  float v = clamp(body + ridge * density * 0.85, 0.0, 1.0);

  vec3 color;
  float alpha;
  if (u_dark > 0.5) {
    // Dark: a smooth ramp, one flat colour per pixel, navy body up to an
    // ice-white core where the filaments run.
    vec3 deep = vec3(0.05, 0.13, 0.45);
    vec3 mid = vec3(0.11, 0.33, 0.9);
    vec3 core = vec3(0.6, 0.82, 1.0);
    color = mix(deep, mid, smoothstep(0.1, 0.55, v));
    color = mix(color, core, smoothstep(0.6, 0.95, v));
    alpha = smoothstep(0.04, 0.5, v) * 0.9;
  } else {
    // Light: ordered dither into five tones, pale sky up to saturated cobalt,
    // in pure blues (darker blues at low alpha read lavender over white).
    float level = floor(v * 4.0 + bayer(px)) / 4.0;
    color = vec3(0.62, 0.78, 1.0);
    alpha = 0.4;
    if (level > 0.3) { color = vec3(0.36, 0.6, 1.0); alpha = 0.6; }
    if (level > 0.55) { color = vec3(0.14, 0.44, 1.0); alpha = 0.82; }
    if (level > 0.8) { color = vec3(0.02, 0.3, 0.96); alpha = 0.95; }
    alpha *= step(0.05, level);
  }

  outColor = vec4(color * alpha, alpha);
}`;

/** Each dither pixel is this many CSS pixels square. */
const PIXEL = 4;
/** Starting time, so the still frame and the first frame already show smoke. */
const T0 = 30;

function compile(gl: WebGL2RenderingContext, type: number, source: string) {
  const shader = gl.createShader(type);
  if (!shader) return null;
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
    console.warn("Hero shader:", gl.getShaderInfoLog(shader));
    gl.deleteShader(shader);
    return null;
  }
  return shader;
}

export function HeroShader({ className }: { className?: string }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const theme = useAppTheme();
  const darkRef = useRef(theme === "dark");
  const redrawRef = useRef<(() => void) | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    darkRef.current = theme === "dark";
    redrawRef.current?.();
  }, [theme]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const gl = canvas.getContext("webgl2", { antialias: false, premultipliedAlpha: true });
    if (!gl) {
      setFailed(true);
      return;
    }

    const vs = compile(gl, gl.VERTEX_SHADER, VERTEX);
    const fs = compile(gl, gl.FRAGMENT_SHADER, FRAGMENT);
    const program = gl.createProgram();
    if (!vs || !fs || !program) {
      setFailed(true);
      return;
    }
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      console.warn("Hero shader:", gl.getProgramInfoLog(program));
      setFailed(true);
      return;
    }
    gl.useProgram(program);

    // One triangle that covers the viewport.
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const aPos = gl.getAttribLocation(program, "a_pos");
    gl.enableVertexAttribArray(aPos);
    gl.vertexAttribPointer(aPos, 2, gl.FLOAT, false, 0, 0);

    const uRes = gl.getUniformLocation(program, "u_res");
    const uTime = gl.getUniformLocation(program, "u_time");
    const uDark = gl.getUniformLocation(program, "u_dark");

    let time = T0;
    // One canvas pixel per smoke pixel; CSS scales it up, pixelated.
    const fit = () => {
      const width = Math.max(1, Math.round(canvas.clientWidth / PIXEL));
      const height = Math.max(1, Math.round(canvas.clientHeight / PIXEL));
      if (canvas.width !== width || canvas.height !== height) {
        canvas.width = width;
        canvas.height = height;
      }
      gl.viewport(0, 0, width, height);
    };
    const draw = () => {
      gl.uniform2f(uRes, canvas.width, canvas.height);
      gl.uniform1f(uTime, time);
      gl.uniform1f(uDark, darkRef.current ? 1 : 0);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    };

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    let frame = 0;
    let last = 0;
    let visible = true;

    const tick = (now: number) => {
      if (last) time += Math.min((now - last) / 1000, 0.1);
      last = now;
      draw();
      frame = requestAnimationFrame(tick);
    };
    const start = () => {
      if (frame || reducedMotion.matches || !visible || document.hidden) return;
      last = 0;
      frame = requestAnimationFrame(tick);
    };
    const stop = () => {
      cancelAnimationFrame(frame);
      frame = 0;
    };
    const sync = () => {
      if (reducedMotion.matches || !visible || document.hidden) {
        stop();
        draw();
      } else {
        start();
      }
    };

    redrawRef.current = () => {
      if (!frame) draw();
    };

    fit();
    draw();
    sync();

    const resize = new ResizeObserver(() => {
      fit();
      if (!frame) draw();
    });
    resize.observe(canvas);
    const intersection = new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      sync();
    });
    intersection.observe(canvas);
    document.addEventListener("visibilitychange", sync);
    reducedMotion.addEventListener("change", sync);

    return () => {
      stop();
      redrawRef.current = null;
      resize.disconnect();
      intersection.disconnect();
      document.removeEventListener("visibilitychange", sync);
      reducedMotion.removeEventListener("change", sync);
      gl.deleteBuffer(buffer);
      gl.deleteProgram(program);
      gl.deleteShader(vs);
      gl.deleteShader(fs);
    };
  }, []);

  if (failed) return null;
  return (
    <canvas
      ref={canvasRef}
      aria-hidden
      className={className}
      style={{ imageRendering: "pixelated" }}
    />
  );
}
