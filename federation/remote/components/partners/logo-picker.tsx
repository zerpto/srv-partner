/**
 * A record's logo: picked from the device and shown at once. The form keeps the file and uploads
 * it when it saves (`PUT .../logo`); nothing is sent from here.
 */
import { PhotoIcon, TrashIcon } from "@heroicons/react/20/solid";
import { useId } from "react";
import { useHost } from "../../host";
import { LOGO_TYPES, MAX_LOGO_BYTES } from "../../lib/vendor-files";

export function LogoPicker({
  url,
  onPick,
  onRemove,
  onReject,
}: {
  /** The picture to show (a saved link or an object URL), or "" for none. */
  url: string;
  onPick: (file: File) => void;
  onRemove: () => void;
  /** The picked file is not a PNG, JPEG or WebP, or is over 2 MB. */
  onReject: () => void;
}) {
  const labels = useHost().t.form.logo;
  const id = useId();
  const pick = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (file) {
      if (LOGO_TYPES.includes(file.type) && file.size <= MAX_LOGO_BYTES) onPick(file);
      else onReject();
    }
    event.target.value = "";
  };

  return (
    <div className="flex w-28 flex-col gap-2">
      <span className="text-sm font-medium text-zinc-900 dark:text-white">{labels.title}</span>
      <label
        htmlFor={id}
        className="has-focus-visible:outline-brand-600 relative grid aspect-square w-28 cursor-pointer place-items-center overflow-hidden rounded-xl border border-dashed border-zinc-300 bg-zinc-50 hover:border-zinc-400 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 dark:border-white/15 dark:bg-white/5"
      >
        {url ? (
          <img src={url} alt="" className="absolute inset-0 size-full object-contain p-2" />
        ) : (
          <span className="flex flex-col items-center gap-1 px-2 text-center text-xs text-zinc-500 dark:text-zinc-400">
            <PhotoIcon aria-hidden="true" className="size-6 text-zinc-400" />
            {labels.add}
          </span>
        )}
        <input
          id={id}
          type="file"
          accept={LOGO_TYPES.join(",")}
          onChange={pick}
          className="sr-only"
        />
        <span className="sr-only">{url ? labels.change : labels.add}</span>
      </label>
      {url ? (
        <button
          type="button"
          onClick={onRemove}
          className="hover:text-danger-700 dark:hover:text-danger-400 flex w-fit items-center gap-1 text-xs text-zinc-500 dark:text-zinc-400"
        >
          <TrashIcon aria-hidden="true" className="size-3.5" />
          {labels.remove}
        </button>
      ) : (
        <p className="text-xs text-zinc-500 dark:text-zinc-400">{labels.hint}</p>
      )}
    </div>
  );
}
