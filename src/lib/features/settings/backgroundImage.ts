const WIDTH = 1120;
const HEIGHT = 620;
const MAX_FILE_BYTES = 24 * 1024 * 1024;

export async function cropBackgroundImage(file: File): Promise<ArrayBuffer> {
  if (file.size > MAX_FILE_BYTES || !/\.(png|jpe?g)$/i.test(file.name)) {
    throw new Error("Expected a PNG or JPG image up to 24 MB");
  }
  const header = new Uint8Array(await file.slice(0, 8).arrayBuffer());
  const png = [137, 80, 78, 71, 13, 10, 26, 10].every((byte, index) => header[index] === byte);
  const jpeg = header[0] === 255 && header[1] === 216 && header[2] === 255;
  if (!png && !jpeg) throw new Error("Expected PNG or JPG image data");

  const bitmap = await createImageBitmap(file);
  const canvas = document.createElement("canvas");
  canvas.width = WIDTH;
  canvas.height = HEIGHT;
  try {
    const context = canvas.getContext("2d");
    if (!context) throw new Error("Canvas is unavailable");
    const scale = Math.max(WIDTH / bitmap.width, HEIGHT / bitmap.height);
    const cropWidth = WIDTH / scale;
    const cropHeight = HEIGHT / scale;
    context.imageSmoothingQuality = "high";
    context.drawImage(bitmap, (bitmap.width - cropWidth) / 2, (bitmap.height - cropHeight) / 2,
      cropWidth, cropHeight, 0, 0, WIDTH, HEIGHT);
  } finally {
    bitmap.close();
  }
  try {
    const blob = await new Promise<Blob>((resolve, reject) => {
      canvas.toBlob((result) => result ? resolve(result) : reject(new Error("Could not encode background")), "image/png");
    });
    return await blob.arrayBuffer();
  } finally {
    canvas.width = 0;
    canvas.height = 0;
  }
}
