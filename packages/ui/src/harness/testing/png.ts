import { crc32, deflateSync, inflateSync } from "node:zlib";

/** An image as its pixels: four bytes each (red, green, blue, alpha), row after row. */
export type Image = {
  readonly width: number;
  readonly height: number;
  readonly rgba: Uint8Array;
};

const SIGNATURE = Uint8Array.of(0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a);
// What a chunk holds around its content: its length and its type before, its checksum after.
const LENGTH_BYTES = 4;
const TYPE_BYTES = 4;
const CHECKSUM_BYTES = 4;
const HEADER_BYTES = 13;
const BITS_PER_CHANNEL = 8;
const LEVELS_PER_CHANNEL = 256;
const RGBA_CHANNELS = 4;
// The colour types of PNG a screenshot is written in, and the channels of each.
const TRUECOLOUR = 2;
const TRUECOLOUR_WITH_ALPHA = 6;
const CHANNELS_OF_COLOUR_TYPE: Readonly<Record<number, number>> = {
  [TRUECOLOUR]: 3,
  [TRUECOLOUR_WITH_ALPHA]: RGBA_CHANNELS,
};
const OPAQUE = 255;

type Header = { readonly width: number; readonly height: number; readonly channels: number };

function headerOf(content: Buffer): Header {
  const [depth, colourType, , , interlace] = content.subarray(8);
  const channels = CHANNELS_OF_COLOUR_TYPE[colourType ?? 0];
  if (depth !== BITS_PER_CHANNEL || channels === undefined || interlace !== 0) {
    throw new Error(
      `A screenshot is read as a PNG of 8 bits per channel, RGB or RGBA, not interlaced; this one has ${depth} bits, the colour type ${colourType} and the interlace ${interlace}.`,
    );
  }
  return { width: content.readUInt32BE(0), height: content.readUInt32BE(4), channels };
}

// The predictor of the fourth filter of PNG: of the byte on the left, the one above and the one
// above on the left, the nearest to left + above - above left.
function paeth(left: number, above: number, aboveLeft: number): number {
  const estimate = left + above - aboveLeft;
  const toLeft = Math.abs(estimate - left);
  const toAbove = Math.abs(estimate - above);
  const toAboveLeft = Math.abs(estimate - aboveLeft);
  if (toLeft <= toAbove && toLeft <= toAboveLeft) {
    return left;
  }
  return toAbove <= toAboveLeft ? above : aboveLeft;
}

// What each filter of PNG adds to a written byte, in the order of their numbers.
const PREDICTORS: readonly ((left: number, above: number, aboveLeft: number) => number)[] = [
  () => 0,
  (left) => left,
  (_left, above) => above,
  (left, above) => Math.floor((left + above) / 2),
  paeth,
];

/** Undoes the filter of each row: gives the rows of the image, `channels` bytes per pixel. */
function unfiltered(filtered: Uint8Array, { width, height, channels }: Header): Uint8Array {
  const stride = width * channels;
  const rows = new Uint8Array(stride * height);
  for (let row = 0; row < height; row += 1) {
    const predictor = PREDICTORS[filtered[row * (stride + 1)] ?? 0];
    if (predictor === undefined) {
      throw new Error("A row of the PNG has a filter that does not exist.");
    }
    for (let column = 0; column < stride; column += 1) {
      const at = row * stride + column;
      const left = column < channels ? 0 : (rows[at - channels] ?? 0);
      const above = row === 0 ? 0 : (rows[at - stride] ?? 0);
      const aboveLeft = row === 0 || column < channels ? 0 : (rows[at - stride - channels] ?? 0);
      const written = filtered[row * (stride + 1) + 1 + column] ?? 0;
      rows[at] = (written + predictor(left, above, aboveLeft)) % LEVELS_PER_CHANNEL;
    }
  }
  return rows;
}

function withAlpha(rows: Uint8Array, { width, height, channels }: Header): Uint8Array {
  if (channels === RGBA_CHANNELS) {
    return rows;
  }
  const rgba = new Uint8Array(width * height * RGBA_CHANNELS).fill(OPAQUE);
  for (let pixel = 0; pixel < width * height; pixel += 1) {
    rgba.set(rows.subarray(pixel * channels, (pixel + 1) * channels), pixel * RGBA_CHANNELS);
  }
  return rgba;
}

/**
 * The pixels of a PNG file as a browser writes a screenshot. Throws for a PNG of another kind
 * (a palette, sixteen bits, interlaced).
 */
export function decodePng(file: Buffer): Image {
  let header: Header | undefined;
  const compressed: Buffer[] = [];
  let offset = SIGNATURE.length;
  while (offset < file.length) {
    const length = file.readUInt32BE(offset);
    const start = offset + LENGTH_BYTES + TYPE_BYTES;
    const type = file.toString("latin1", offset + LENGTH_BYTES, start);
    const content = file.subarray(start, start + length);
    if (type === "IHDR") {
      header = headerOf(content);
    } else if (type === "IDAT") {
      compressed.push(content);
    }
    offset = start + length + CHECKSUM_BYTES;
  }
  if (header === undefined) {
    throw new Error("The file is not a PNG: it has no header.");
  }
  const rows = unfiltered(inflateSync(Buffer.concat(compressed)), header);
  return { width: header.width, height: header.height, rgba: withAlpha(rows, header) };
}

function chunk(type: string, content: Uint8Array): Buffer {
  const typed = Buffer.concat([Buffer.from(type, "latin1"), content]);
  const length = Buffer.alloc(LENGTH_BYTES);
  length.writeUInt32BE(content.length);
  const checksum = Buffer.alloc(CHECKSUM_BYTES);
  checksum.writeUInt32BE(crc32(typed));
  return Buffer.concat([length, typed, checksum]);
}

/** The image as a PNG file. */
export function encodePng({ width, height, rgba }: Image): Buffer {
  const header = Buffer.alloc(HEADER_BYTES);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header.set([BITS_PER_CHANNEL, TRUECOLOUR_WITH_ALPHA], 8);
  const stride = width * RGBA_CHANNELS;
  // Each row after the byte of its filter: none.
  const rows = new Uint8Array((stride + 1) * height);
  for (let row = 0; row < height; row += 1) {
    rows.set(rgba.subarray(row * stride, (row + 1) * stride), row * (stride + 1) + 1);
  }
  return Buffer.concat([
    SIGNATURE,
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(rows)),
    chunk("IEND", new Uint8Array(0)),
  ]);
}

const RED = [255, 0, 0, OPAQUE] as const;
const WHITE = [255, 255, 255, OPAQUE] as const;

/**
 * Where two images of the same size differ, by one level of one channel or more: the number of
 * such pixels, and an image that draws them in red on white. Throws for two sizes.
 */
export function differenceBetween(
  one: Image,
  other: Image,
): { readonly pixels: number; readonly drawn: Image } {
  const { width, height } = one;
  if (other.width !== width || other.height !== height) {
    throw new Error(
      `The images have two sizes, ${width} by ${height} and ${other.width} by ${other.height}.`,
    );
  }
  const drawn = new Uint8Array(width * height * RGBA_CHANNELS);
  let pixels = 0;
  for (let at = 0; at < drawn.length; at += RGBA_CHANNELS) {
    const differs = RED.some((_, channel) => one.rgba[at + channel] !== other.rgba[at + channel]);
    pixels += differs ? 1 : 0;
    drawn.set(differs ? RED : WHITE, at);
  }
  return { pixels, drawn: { width, height, rgba: drawn } };
}
