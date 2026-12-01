const source = await dioxus.recv();
try {
  await navigator.clipboard.writeText(source);
  return null;
} catch (error) {
  return String(error);
}
