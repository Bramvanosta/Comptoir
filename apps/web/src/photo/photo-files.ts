/**
 * The photo of a sheet as the window holds it: a file dropped or pasted, sent to the core in base 64,
 * and the JPEG the core made ready, shown from an address of the page (`blob:`), whatever the photo
 * given was. Safari 13.1 has no `Blob.arrayBuffer`: a file is read through a `FileReader`.
 */

/**
 * What a drag carries. Safari 13.1 has no `DragEvent`: a drag is a `MouseEvent` of WebKit, which
 * carries its `dataTransfer` all the same, read here whatever the interface of the event.
 */
export function transferOf(event: Event): DataTransfer | null {
  if (!("dataTransfer" in event)) {
    return null;
  }
  const carried: unknown = event.dataTransfer;
  return carried instanceof DataTransfer ? carried : null;
}

/** The first file a drop or a paste carries, or none. */
export function fileIn(transfer: DataTransfer | null): File | undefined {
  if (transfer === null) {
    return undefined;
  }
  for (const item of Array.from(transfer.items)) {
    const file = item.kind === "file" ? item.getAsFile() : null;
    if (file !== null) {
      return file;
    }
  }
  return undefined;
}

/** Every file a drop carries, in the order it carries them, none for a drop of anything else. */
export function filesIn(transfer: DataTransfer | null): File[] {
  if (transfer === null) {
    return [];
  }
  return Array.from(transfer.items).flatMap((item) => {
    const file = item.kind === "file" ? item.getAsFile() : null;
    return file === null ? [] : [file];
  });
}

/** Whether a drag carries a file, so that the screen takes its drop. */
export function carriesAFile(transfer: DataTransfer | null): boolean {
  return transfer !== null && Array.from(transfer.types).includes("Files");
}

/** The bytes of a file in base 64, without the head of a data address. */
export function base64Of(file: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const read = typeof reader.result === "string" ? reader.result : "";
      resolve(read.slice(read.indexOf(",") + 1));
    };
    reader.onerror = () => reject(reader.error ?? new Error("The file could not be read."));
    reader.readAsDataURL(file);
  });
}

/** An address of the page that shows a JPEG given in base 64, to revoke once no longer shown. */
export function addressOfJpeg(base64: string): string {
  const read = atob(base64);
  const bytes = new Uint8Array(read.length);
  for (let index = 0; index < read.length; index += 1) {
    bytes[index] = read.charCodeAt(index);
  }
  return URL.createObjectURL(new Blob([bytes], { type: "image/jpeg" }));
}
