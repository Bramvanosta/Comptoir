import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  CameraIcon,
  ImageIcon,
  Panel,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  SpinnerIcon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import type { PhotoGiven, PhotoReading } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { Path } from "../routes/paths.ts";
import { addressOfJpeg, base64Of, carriesAFile, fileIn, transferOf } from "./photo-files.ts";
import { RecipeDraftForm } from "./recipe-draft.tsx";
import "./recipe-photo.css";

/** How often the screen asks the core where the reading stands while it reads. */
const ASKED_EVERY_MS = 1000;

const NO_READING: PhotoReading = { state: "none" };

/** The badge of the sheet: the camera, in the lavender of Prune A's sheet of a photo. */
const PHOTO_BADGE = { colour: BadgeColour.Lavender, icon: CameraIcon } as const;

/** The photo of the reading, as the core made it ready: an address of the page and its name. */
type ShownPhoto = { readonly address: string; readonly name: string | null };

/**
 * The photo of the reading held, once the core made it ready, asked again each time the reading
 * is read until it comes; `forget` drops it when another reading starts. The address of the page
 * is revoked once the photo is no longer shown.
 */
function useReadingPhoto(reading: PhotoReading | undefined): {
  readonly photo: ShownPhoto | undefined;
  readonly forget: () => void;
} {
  const [photo, setPhoto] = useState<ShownPhoto | undefined>(undefined);
  // The number of the reading the photo is asked for: an answer for one before is dropped.
  const asked = useRef(0);
  const askThePhoto = useEffectEvent(() => {
    const number = asked.current;
    desktopApi.readReadingPhoto().then(
      (ready) => {
        if (ready !== null && number === asked.current) {
          setPhoto({ address: addressOfJpeg(ready.jpeg), name: ready.name });
        }
      },
      () => undefined,
    );
  });
  // Asked once a reading is held, then every second while it reads, until it comes.
  const isHeld = reading !== undefined && reading.state !== "none";
  const isReading = reading?.state === "reading";
  const hasPhoto = photo !== undefined;
  useEffect(() => {
    if (!isHeld || hasPhoto) {
      return undefined;
    }
    askThePhoto();
    if (!isReading) {
      return undefined;
    }
    const timer = window.setInterval(askThePhoto, ASKED_EVERY_MS);
    return () => window.clearInterval(timer);
  }, [isHeld, isReading, hasPhoto]);
  useEffect(() => {
    return () => {
      if (photo !== undefined) {
        URL.revokeObjectURL(photo.address);
      }
    };
  }, [photo]);
  return {
    photo,
    forget: () => {
      asked.current += 1;
      setPhoto(undefined);
    },
  };
}

/** Where to drop, paste or choose the photo, and what leaves the Mac for its reading. */
function PhotoDrop({ onChoose }: { readonly onChoose: () => void }): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      <div className="photo-drop">
        <h3>{t("recipes.photo.drop")}</h3>
        <p>{t("recipes.photo.dropHint")}</p>
        <Button variant={ButtonVariant.Primary} onClick={onChoose}>
          <ImageIcon />
          {t("recipes.photo.choose")}
        </Button>
        <p className="photo-small">{t("recipes.photo.airDrop")}</p>
      </div>
      <p className="photo-leaves">{t("recipes.photo.leaves")}</p>
    </>
  );
}

/**
 * The photo of the sheet, as Prune A draws the paper beside what is read: the name of its file
 * above it, with "Changer de photo" once the draft shows, and the photo dimmed while it is read.
 */
function SheetPhoto({
  photo,
  isRead,
  onChange,
}: {
  readonly photo: ShownPhoto | undefined;
  readonly isRead: boolean;
  /** Chooses another photo, once the draft shows. */
  readonly onChange?: (() => void) | undefined;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <figure className="photo-sheet" data-dim={isRead ? undefined : ""}>
      <div className="photo-sheet-paper">
        {photo === undefined ? null : <img src={photo.address} alt={t("recipes.photo.photo")} />}
      </div>
      {photo === undefined ? null : (
        <figcaption>
          <span className="ui-label">{photo.name ?? t("recipes.photo.pasted")}</span>
          {onChange === undefined ? null : (
            <Button variant={ButtonVariant.Plain} size={ButtonSize.Small} onClick={onChange}>
              {t("recipes.photo.changePhoto")}
            </Button>
          )}
        </figcaption>
      )}
    </figure>
  );
}

/** What the reading says beside the photo: under way, failed and what to do, or read. */
function ReadingState({
  reading,
  canRetry,
  onRetry,
  onChoose,
}: {
  readonly reading: Extract<PhotoReading, { state: "reading" | "failed" }>;
  readonly canRetry: boolean;
  readonly onRetry: () => void;
  readonly onChoose: () => void;
}): ReactNode {
  const { t } = useTranslation();
  if (reading.state === "reading") {
    return (
      <>
        <SpinnerIcon className="photo-spinner" />
        <h3>{t("recipes.photo.reading")}</h3>
        <p>{t("recipes.photo.readingHint")}</p>
      </>
    );
  }
  return (
    <>
      <p className="photo-failure">
        <strong>{reading.shown.title}</strong> {reading.shown.hint}
      </p>
      <div className="photo-actions">
        {canRetry ? (
          <Button variant={ButtonVariant.Primary} onClick={onRetry}>
            {t("recipes.photo.retry")}
          </Button>
        ) : null}
        <Button onClick={onChoose}>{t("recipes.photo.another")}</Button>
      </div>
    </>
  );
}

/**
 * A new recipe from the photo of its sheet (CPT-24.8), in a sheet over the list of recipes, as
 * Prune A draws it: the photo is dropped, pasted (⌘V) or chosen in the open panel, and the core
 * reads it off the thread of the window, the sheet asking where it stands every second. Beside the
 * photo, the reading under way, or why it failed in the core's words, with a new try or another
 * photo; then the draft to check (CPT-24.9). A reading started is held by the core: the sheet
 * opened again shows where it stands. Annuler, or Escape, cancels it and goes back to the list of
 * recipes, the focus on what opened the sheet.
 */
export function RecipePhotoSheet({
  opener,
}: {
  /** "Nouvelle recette", whose menu opens the sheet and which takes the focus back. */
  readonly opener: RefObject<HTMLElement | null>;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [reading, setReading] = useState<PhotoReading | undefined>(undefined);
  const [isUnreachable, setIsUnreachable] = useState(false);
  // The photo last sent, which "Réessayer" sends again.
  const [given, setGiven] = useState<PhotoGiven | undefined>(undefined);
  const { photo, forget } = useReadingPhoto(reading);

  useEffect(() => {
    let isShown = true;
    desktopApi.readPhotoReading().then(
      (held) => {
        if (isShown) {
          setReading(held);
        }
      },
      () => {
        if (isShown) {
          setReading(NO_READING);
          setIsUnreachable(true);
        }
      },
    );
    return () => {
      isShown = false;
    };
  }, []);

  const isReading = reading?.state === "reading";
  useEffect(() => {
    if (!isReading) {
      return undefined;
    }
    const timer = window.setInterval(() => {
      desktopApi.readPhotoReading().then(setReading, () => undefined);
    }, ASKED_EVERY_MS);
    return () => window.clearInterval(timer);
  }, [isReading]);

  async function start(photoGiven: PhotoGiven): Promise<void> {
    setGiven(photoGiven);
    forget();
    setIsUnreachable(false);
    try {
      setReading(await desktopApi.startPhotoReading(photoGiven));
    } catch {
      setIsUnreachable(true);
    }
  }

  async function startFile(file: File, isPasted: boolean): Promise<void> {
    const base64 = await base64Of(file);
    await start(isPasted ? { kind: "bytes", base64 } : { kind: "bytes", base64, name: file.name });
  }

  async function choose(): Promise<void> {
    try {
      const path = await desktopApi.chooseRecipePhoto();
      if (path !== null) {
        await start({ kind: "path", path });
      }
    } catch {
      setIsUnreachable(true);
    }
  }

  async function cancel(): Promise<void> {
    await desktopApi.cancelPhotoReading().catch(() => undefined);
    void navigate(Path.Home);
  }

  const onPaste = useEffectEvent((event: ClipboardEvent) => {
    const file = fileIn(event.clipboardData);
    if (file !== undefined) {
      event.preventDefault();
      void startFile(file, true);
    }
  });
  useEffect(() => {
    const pasted = (event: ClipboardEvent) => onPaste(event);
    document.addEventListener("paste", pasted);
    return () => document.removeEventListener("paste", pasted);
  }, []);

  // A photo dropped anywhere in the window while the sheet shows: the window takes the drag of a
  // file, so that the drop is its own and not the opening of the file.
  const onDrop = useEffectEvent((event: Event) => {
    const file = fileIn(transferOf(event));
    if (file !== undefined) {
      event.preventDefault();
      void startFile(file, false);
    }
  });
  useEffect(() => {
    const takeTheDrag = (event: Event) => {
      if (carriesAFile(transferOf(event))) {
        event.preventDefault();
      }
    };
    const dropped = (event: Event) => onDrop(event);
    document.addEventListener("dragover", takeTheDrag);
    document.addEventListener("drop", dropped);
    return () => {
      document.removeEventListener("dragover", takeTheDrag);
      document.removeEventListener("drop", dropped);
    };
  }, []);

  const unreachable = (
    <p className="photo-unreachable" role="status">
      {isUnreachable ? t("recipes.photo.unreachable") : ""}
    </p>
  );
  const cancelButton = <Button onClick={() => void cancel()}>{t("recipes.photo.cancel")}</Button>;
  const isDrafted = reading?.state === "drafted";
  return (
    <Sheet
      opener={opener}
      open
      onOpenChange={(isOpen) => {
        if (!isOpen) {
          void cancel();
        }
      }}
      title={t("recipes.photo.title")}
      {...(isDrafted ? { text: t("recipes.photo.draft.subtitle") } : {})}
      badge={PHOTO_BADGE}
      width={SheetWidth.Wide}
    >
      {reading === undefined ? (
        <SheetActions>{cancelButton}</SheetActions>
      ) : reading.state === "none" ? (
        <>
          <SheetPart>
            {unreachable}
            <PhotoDrop onChoose={() => void choose()} />
          </SheetPart>
          <SheetActions>{cancelButton}</SheetActions>
        </>
      ) : reading.state === "drafted" ? (
        <RecipeDraftForm
          draft={reading.draft}
          photo={<SheetPhoto photo={photo} isRead onChange={() => void choose()} />}
          above={unreachable}
          onCancel={() => void cancel()}
        />
      ) : (
        <>
          <SheetPart>
            {unreachable}
            <div className="photo-reading">
              <SheetPhoto photo={photo} isRead={reading.state !== "reading"} />
              <Panel>
                <div className="photo-state" role="status">
                  <ReadingState
                    reading={reading}
                    canRetry={given !== undefined}
                    onRetry={() => {
                      if (given !== undefined) {
                        void start(given);
                      }
                    }}
                    onChoose={() => void choose()}
                  />
                </div>
              </Panel>
            </div>
          </SheetPart>
          <SheetActions>{cancelButton}</SheetActions>
        </>
      )}
    </Sheet>
  );
}
