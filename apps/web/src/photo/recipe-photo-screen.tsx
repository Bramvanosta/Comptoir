import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonType,
  ButtonVariant,
  CameraIcon,
  ImageIcon,
  Panel,
  SpinnerIcon,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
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
import { RecipeDraftForm } from "./recipe-draft.tsx";
import { addressOfJpeg, base64Of, carriesAFile, fileIn, transferOf } from "./photo-files.ts";
import "./recipe-photo.css";

/** How often the screen asks the core where the reading stands while it reads. */
const ASKED_EVERY_MS = 1000;

const NO_READING: PhotoReading = { state: "none" };

/** The form of the draft, which the button of the head submits too. */
const DRAFT_FORM = "recipe-draft";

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
        <Badge colour={BadgeColour.CatLavender} icon={CameraIcon} size={BadgeSize.Large} />
        <h2>{t("recipes.photo.drop")}</h2>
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

/** The photo of the sheet, dimmed while it is read, with the name of its file. */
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
      {photo === undefined ? (
        <div className="photo-sheet-blank" />
      ) : (
        <img src={photo.address} alt={t("recipes.photo.photo")} />
      )}
      {photo === undefined ? null : (
        <figcaption>
          <span>{photo.name ?? t("recipes.photo.pasted")}</span>
          {onChange === undefined ? null : (
            <button type="button" className="photo-change" onClick={onChange}>
              {t("recipes.photo.changePhoto")}
            </button>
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
        <h2>{t("recipes.photo.reading")}</h2>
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
 * A new recipe from the photo of its sheet (CPT-24.8): the photo is dropped, pasted (⌘V) or chosen
 * in the open panel, and the core reads it off the thread of the window, the screen asking where it
 * stands every second. Beside the photo, the reading under way, or why it failed in the core's
 * words, with a new try or another photo. A reading started is held by the core: the screen opened
 * again shows where it stands. Annuler cancels it and goes back to the list of recipes.
 */
export function RecipePhotoScreen(): ReactElement {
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

  // A photo dropped anywhere in the window while the screen shows: the window takes the drag of a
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

  const isDrafted = reading?.state === "drafted";
  return (
    <div className="photo-screen">
      <div className="photo-head">
        <div>
          <p className="ui-label">{t("recipes.title")}</p>
          <h1>{t("recipes.photo.title")}</h1>
          {isDrafted ? <p className="photo-subtitle">{t("recipes.photo.draft.subtitle")}</p> : null}
        </div>
        <div className="photo-head-actions">
          <Button onClick={() => void cancel()}>{t("recipes.photo.cancel")}</Button>
          {isDrafted ? (
            <Button type={ButtonType.Submit} variant={ButtonVariant.Primary} form={DRAFT_FORM}>
              {t("recipes.photo.draft.create")}
            </Button>
          ) : null}
        </div>
      </div>
      <p className="photo-unreachable" role="status">
        {isUnreachable ? t("recipes.photo.unreachable") : ""}
      </p>
      {reading === undefined ? null : reading.state === "none" ? (
        <PhotoDrop onChoose={() => void choose()} />
      ) : (
        <div className="photo-reading">
          <SheetPhoto
            photo={photo}
            isRead={reading.state !== "reading"}
            onChange={reading.state === "drafted" ? () => void choose() : undefined}
          />
          {reading.state === "drafted" ? (
            <RecipeDraftForm id={DRAFT_FORM} draft={reading.draft} onCancel={() => void cancel()} />
          ) : (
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
          )}
        </div>
      )}
    </div>
  );
}
