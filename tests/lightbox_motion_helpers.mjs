// Test-side observation of the compositor's complete painted transform.
export function lightboxPose(image) {
  const style = getComputedStyle(image);
  const translate = style.translate === 'none' ? [0, 0] : style.translate.split(/\s+/).map(parseFloat);
  const scale = style.scale === 'none' ? [1, 1] : style.scale.split(/\s+/).map(Number);
  const matrix = new DOMMatrix(style.transform);
  // DOMMatrix.translate() takes a float32 path in Chromium. Compose the six
  // values in JS doubles so the observer does not introduce a centering error.
  const sx = scale[0], sy = scale[1] ?? scale[0];
  const a = matrix.a * sx, b = matrix.b * sy, c = matrix.c * sx, d = matrix.d * sy;
  let x = matrix.e * sx + translate[0], y = matrix.f * sy + (translate[1] ?? 0);
  // Existing contracts express pan about the fitted photo's centre. The pin
  // paints about its top-left, so convert coordinates without rounding values.
  if (style.transformOrigin.split(/\s+/).slice(0, 2).every(value => parseFloat(value) === 0)) {
    x += parseFloat(style.width) * (a - 1) / 2;
    y += parseFloat(style.height) * (d - 1) / 2;
  }
  matrix.a=a; matrix.b=b; matrix.c=c; matrix.d=d; matrix.e=x; matrix.f=y;
  return matrix;
}

export async function lightboxSettled(image) {
  const deadline = performance.now() + 10000;
  let stable = 0;
  while (image?.isConnected) {
    const active = image.getAnimations().some(animation => animation.pending || ['running', 'paused'].includes(animation.playState));
    if (!active && Number(getComputedStyle(image).opacity) === 1) {
      if (++stable === 2) return;
    } else stable = 0;
    if (performance.now() > deadline) throw Error('Lightbox photo motion did not settle within 10 seconds');
    await new Promise(requestAnimationFrame);
  }
}

export async function installLightboxMotionHelpers(send) {
  await send('Page.addScriptToEvaluateOnNewDocument', {source:`window.lightboxPose=${lightboxPose.toString()};window.lightboxSettled=${lightboxSettled.toString()};`});
}
