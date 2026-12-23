import { inflateRawSync } from "node:zlib";

// A workbook is a ZIP archive of XML files (ECMA-376); its sheets are named, in their order, by
// `xl/workbook.xml`. The ZIP is read from its central directory (APPNOTE.TXT, 4.3): each entry's
// name, its method (0 stored, 8 deflated), its compressed size and where its local header is.
const END_OF_THE_DIRECTORY = 0x06054b50;
const ENTRY_OF_THE_DIRECTORY = 0x02014b50;
const LOCAL_HEADER = 0x04034b50;
const STORED = 0;
const DEFLATED = 8;

/** The bytes of the file `name` of a ZIP archive, uncompressed. */
function fileOfTheArchive(archive: Buffer, name: string): Buffer {
  const end = archive.lastIndexOf(Buffer.from([0x50, 0x4b, 0x05, 0x06]));
  if (end < 0 || archive.readUInt32LE(end) !== END_OF_THE_DIRECTORY) {
    throw new Error("The file is not a ZIP archive.");
  }
  const entries = archive.readUInt16LE(end + 10);
  let at = archive.readUInt32LE(end + 16);
  for (let entry = 0; entry < entries; entry += 1) {
    if (archive.readUInt32LE(at) !== ENTRY_OF_THE_DIRECTORY) {
      throw new Error("The directory of the ZIP archive is damaged.");
    }
    const method = archive.readUInt16LE(at + 10);
    const compressed = archive.readUInt32LE(at + 20);
    const nameLength = archive.readUInt16LE(at + 28);
    const extraLength = archive.readUInt16LE(at + 30);
    const commentLength = archive.readUInt16LE(at + 32);
    const local = archive.readUInt32LE(at + 42);
    const named = archive.toString("utf8", at + 46, at + 46 + nameLength);
    if (named === name) {
      if (archive.readUInt32LE(local) !== LOCAL_HEADER) {
        throw new Error(`The local header of ${name} is damaged.`);
      }
      const start =
        local + 30 + archive.readUInt16LE(local + 26) + archive.readUInt16LE(local + 28);
      const data = archive.subarray(start, start + compressed);
      if (method === STORED) {
        return data;
      }
      if (method === DEFLATED) {
        return inflateRawSync(data);
      }
      throw new Error(`${name} is compressed by the method ${method}.`);
    }
    at += 46 + nameLength + extraLength + commentLength;
  }
  throw new Error(`The archive holds no ${name}.`);
}

/** A text of XML with its five predefined entities and its numeric references read. */
function unescaped(text: string): string {
  return text
    .replace(/&#x([0-9a-f]+);/giu, (_, hex: string) =>
      String.fromCodePoint(Number.parseInt(hex, 16)),
    )
    .replace(/&#([0-9]+);/gu, (_, decimal: string) => String.fromCodePoint(Number(decimal)))
    .replaceAll("&quot;", '"')
    .replaceAll("&apos;", "'")
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&amp;", "&");
}

/** The names of the sheets of a workbook (`.xlsx`), in their order. */
export function sheetsOfTheWorkbook(workbook: Buffer): string[] {
  const xml = fileOfTheArchive(workbook, "xl/workbook.xml").toString("utf8");
  return [...xml.matchAll(/<sheet\b[^>]*\bname="([^"]*)"/gu)].map(([, name]) =>
    unescaped(name ?? ""),
  );
}
