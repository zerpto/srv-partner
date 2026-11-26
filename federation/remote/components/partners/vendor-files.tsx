/**
 * A vendor's files on the shelves of `@zerpto/ui/attachments`: read only on the view page,
 * editable (drop, pick a category, remove) on the form. A file picked on the form stays on this
 * device until the page's own save uploads it; a removed one is deleted at the same time.
 */
import {
  type Attachment,
  type EditableAttachment,
  useAttachments,
  useEditableAttachments,
} from "@zerpto/ui/attachments";
import { formatDate } from "@zerpto/ui/extension-kit";
import { useEffect, useRef, useState } from "react";
import type { VendorFileKind } from "../../api/types";
import { useClient } from "../../api/use-client";
import { useRemote } from "../../api/use-remote";
import { useHost } from "../../host";
import { newIdempotencyKey } from "../../lib/forms";
import {
  FILE_KINDS,
  FILE_NEED,
  FILE_TYPES,
  formatSize,
  isFileKind,
  MAX_FILE_BYTES,
  MAX_FILES_PER_CALL,
  savedFile,
} from "../../lib/vendor-files";

/** The vendor's saved files; idle without an id. */
function useSavedFiles(vendorId: string | undefined) {
  const client = useClient();
  return useRemote(
    (signal) => client.listAttachments(vendorId ?? "", signal),
    `attachments/${vendorId ?? ""}`,
    Boolean(vendorId),
  );
}

/** The files card of the vendor's view page, and the preview to render after the page. */
export function useVendorFilesView(vendorId: string, enabled: boolean) {
  const { t } = useHost();
  const tf = t.form.files;
  const saved = useSavedFiles(enabled ? vendorId : undefined);
  const files: Attachment[] = (saved.data ?? []).map((file) => ({
    ...savedFile(file),
    kindLabel: tf.kinds[file.kind].label,
    kindShort: tf.kinds[file.kind].short,
  }));
  const rules = FILE_KINDS.map((kind) => ({
    kind,
    label: tf.kinds[kind].label,
    need: FILE_NEED[kind],
  }));
  const shelf = useAttachments(files, rules);
  return {
    // While loading, or when the list can't be read, no card: the page has what it has.
    card: saved.isSuccess ? shelf.card : null,
    preview: shelf.preview,
    failed: saved.isError,
  };
}

/** A file on the form's shelf. A picked one keeps the `File` to upload. */
type Entry = EditableAttachment & { file?: File };

export type FileSync = {
  /** Calls that went through. */
  done: number;
  /** One sentence per file that did not. */
  problems: string[];
};

/**
 * The vendor form's shelf. `vendorId` is the saved vendor (none for a new one). Call `check()`
 * before saving and `sync(id)` after the record is saved.
 */
export function useVendorFilesForm({
  vendorId,
  archived,
  enabled,
}: {
  vendorId: string | undefined;
  archived: boolean;
  enabled: boolean;
}) {
  const { t, locale, notify } = useHost();
  const tf = t.form.files;
  const client = useClient();
  const saved = useSavedFiles(enabled ? vendorId : undefined);
  const [files, setFiles] = useState<Entry[]>([]);
  /** Saved files taken off the shelf, deleted by the next save. */
  const [removed, setRemoved] = useState<Entry[]>([]);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const keys = useRef(new Map<string, string>());

  // The saved files come in once; a file picked meanwhile stays.
  useEffect(() => {
    const data = saved.data;
    if (!data) return;
    setFiles((current) => [
      ...data
        .filter((file) => !removed.some((gone) => gone.id === file.id))
        .map((file) => savedFile(file)),
      ...current.filter((file) => file.local),
    ]);
    // `removed` is only read: a removal must not bring the list back in.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [saved.data]);

  const waiting = files.filter((file) => file.local).length;
  // Saved files whose category was changed on the shelf, waiting for the next save.
  const refiled = files.filter(
    (file) =>
      !file.local &&
      saved.data?.some((stored) => stored.id === file.id && stored.kind !== file.kind),
  ).length;
  const requiredMissing = FILE_KINDS.filter(
    (kind) => FILE_NEED[kind] === "required" && !files.some((file) => file.kind === kind),
  ).length;
  const clearError = (id: string) =>
    setErrors((current) => {
      const { [id]: _gone, ...rest } = current;
      return rest;
    });

  const shelf = useEditableAttachments({
    title: tf.title,
    subtitle: [
      tf.count(files.length),
      requiredMissing > 0 && tf.requiredMissing(requiredMissing),
      waiting > 0 && (vendorId ? tf.waitingSave(waiting) : tf.waitingCreate(waiting)),
      refiled > 0 && tf.waitingRefile(refiled),
      saved.isError && tf.unavailable,
    ]
      .filter(Boolean)
      .join(" · "),
    files,
    rules: FILE_KINDS.map((kind) => ({
      kind,
      label: tf.kinds[kind].label,
      need: FILE_NEED[kind],
    })),
    accept: FILE_TYPES,
    maxBytes: MAX_FILE_BYTES,
    onAdd: (picked, kind) =>
      setFiles((current) => [
        ...current,
        ...picked.map((file) => ({
          id: newIdempotencyKey(),
          kind,
          name: file.name,
          size: file.size,
          mime: file.type,
          url: URL.createObjectURL(file),
          by: tf.notUploaded,
          at: new Date().toISOString().slice(0, 10),
          local: true,
          file,
        })),
      ]),
    onRemove: (id) => {
      const gone = files.find((file) => file.id === id);
      if (!gone) return;
      if (gone.local) URL.revokeObjectURL(gone.url);
      else setRemoved((current) => [...current, gone]);
      setFiles((current) => current.filter((file) => file.id !== id));
      clearError(id);
    },
    onKindChange: (id, kind) => {
      // A saved file is re-filed by the next save (`PATCH .../attachments/{id}`).
      setFiles((current) => current.map((other) => (other.id === id ? { ...other, kind } : other)));
      clearError(id);
    },
    onReject: (names) => notify?.(tf.rejected(names.join(", ")), "error"),
    errors,
    // The partner service takes no new files for an archived vendor.
    closedNote: archived ? tf.archived : undefined,
    formatSize: (bytes) => formatSize(bytes, locale),
    formatDay: (day) => formatDate(day, locale),
    labels: {
      need: tf.need,
      noKind: tf.noKind,
      kind: tf.kind,
      choose: tf.choose,
      notUploaded: tf.notUploaded,
      dropOrBrowse: tf.dropOrBrowse,
      dropHere: tf.dropHere,
      limits: tf.limits,
      add: tf.add,
      open: tf.open,
      remove: tf.remove,
      missing: tf.missing,
    },
  });

  /** Every picked file needs a category. Marks the ones that have none. */
  function check() {
    const missing = files.filter((file) => file.local && !isFileKind(file.kind));
    setErrors(Object.fromEntries(missing.map((file) => [file.id, tf.chooseKind])));
    return missing.length === 0;
  }

  /** Deletes the removed files, re-files the saved ones whose category changed, and uploads the picked ones, a call per category. */
  async function sync(id: string): Promise<FileSync> {
    let done = 0;
    const problems: string[] = [];

    const stillThere: Entry[] = [];
    for (const file of removed) {
      const result = await client.removeAttachment(id, file.id);
      if (result.ok || result.status === 404) done += 1;
      else {
        stillThere.push(file);
        problems.push(`${tf.row(file.name)} ${tf.notRemovedRow}`);
      }
    }
    setRemoved(stillThere);

    // Saved files now under another category than the one stored.
    const stored = new Map((saved.data ?? []).map((file) => [file.id, file.kind]));
    for (const file of files) {
      if (file.local || !isFileKind(file.kind) || stored.get(file.id) === file.kind) continue;
      const result = await client.updateAttachment(id, file.id, file.kind);
      if (result.ok) done += 1;
      else problems.push(`${tf.row(file.name)} ${tf.notRefiledRow}`);
    }

    const uploaded = new Set<string>();
    for (const kind of FILE_KINDS) {
      const ofKind = files.filter((file) => file.local && file.kind === kind && file.file);
      for (let from = 0; from < ofKind.length; from += MAX_FILES_PER_CALL) {
        const batch = ofKind.slice(from, from + MAX_FILES_PER_CALL);
        // A retry of the same files is the same request, so it keeps its key.
        const signature = `${kind}:${batch.map((file) => file.id).join(",")}`;
        const key = keys.current.get(signature) ?? newIdempotencyKey();
        keys.current.set(signature, key);
        const result = await client.uploadAttachments(
          id,
          kind as VendorFileKind,
          batch.map((file) => file.file as File),
          key,
        );
        if (result.ok) {
          done += 1;
          for (const file of batch) uploaded.add(file.id);
        } else {
          for (const file of batch) problems.push(`${tf.row(file.name)} ${tf.notUploadedRow}`);
        }
      }
    }
    if (uploaded.size > 0) {
      setFiles((current) => current.filter((file) => !uploaded.has(file.id)));
    }
    if (done > 0 && enabled) saved.refetch();
    return { done, problems };
  }

  return {
    card: shelf.card,
    preview: shelf.preview,
    check,
    sync,
    /** Whether the shelf has changes to save. */
    changed: waiting > 0 || removed.length > 0 || refiled > 0,
  };
}
