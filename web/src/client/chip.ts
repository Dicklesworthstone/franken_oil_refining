/** Opens a canvas for 3D, or throws where the browser would draw in software: a photograph serves that visitor better. */
import { WebGLRenderer, type WebGLRendererParameters } from "three";

export function chip(options: WebGLRendererParameters): WebGLRenderer {
  const renderer = new WebGLRenderer({ antialias: true, powerPreference: "high-performance", failIfMajorPerformanceCaveat: true, ...options });
  // Some browsers hand out a software renderer all the same, but they say its name. Firefox says it when asked plainly.
  const gl = renderer.getContext();
  let name = String(gl.getParameter(gl.RENDERER));
  const info = /^webkit webgl$/i.test(name) && gl.getExtension("WEBGL_debug_renderer_info");
  if (info) name = String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL));
  if (/swiftshader|llvmpipe|softpipe|software|basic render/i.test(name)) {
    renderer.dispose();
    throw Error(`no graphics chip: ${name}`);
  }
  // Asking the driver for its messages means waiting for it, once for every shader. `?shaders` asks.
  renderer.debug.checkShaderErrors = new URLSearchParams(location.search).has("shaders");
  return renderer;
}
