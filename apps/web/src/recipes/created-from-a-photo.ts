/**
 * The state the page of a recipe is opened with once the recipe is created from a photo
 * (CPT-24.9): what the banner says, the articles created named by the core.
 */
export const CREATED_FROM_A_PHOTO = (createdShown: string) => ({ createdFromAPhoto: createdShown });

/** What the banner of a recipe created from a photo says, from the state its page was opened with. */
export function createdFromAPhotoIn(state: unknown): string | undefined {
  if (typeof state !== "object" || state === null || !("createdFromAPhoto" in state)) {
    return undefined;
  }
  const { createdFromAPhoto } = state;
  return typeof createdFromAPhoto === "string" ? createdFromAPhoto : undefined;
}
