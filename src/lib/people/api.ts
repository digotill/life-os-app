// The faces in his photos (src-tauri/src/faces) and what he writes about a person (life.rs). It all stays on this computer.
import { invoke } from "@tauri-apps/api/core";
import type { Clip } from "$lib/media/library";
import type { FacePage, FaceState, Who } from "./people-logic";

export const faceState = () => invoke<FaceState>("faces_state");
export const facesStart = () => invoke<void>("faces_start");
export const facesStop = () => invoke<void>("faces_stop");
export const facesClear = () => invoke<void>("faces_clear");
export const facePage = () => invoke<FacePage>("faces_page");
export const facePhotos = (id: number) => invoke<Clip[]>("faces_photos", { id });
export const facePicture = (face: string) => invoke<string>("faces_face", { face });
/** Gives the number of the group now, and the count for `facesBack`. The same goes for the four after it. */
export const nameFace = (id: number, name: string) => invoke<[number, number]>("faces_name", { id, name });
export const sameFace = (a: number, b: number, yes: boolean) => invoke<number>("faces_same", { a, b, yes });
export const notFace = (id: number, keys: string[]) => invoke<number>("faces_not", { id, keys });
export const hideFace = (id: number, on: boolean) => invoke<number>("faces_hide", { id, on });
export const unnameFace = (name: string) => invoke<number>("faces_unname", { name });
/** Takes the last of these back, as long as nothing else was said since. */
export const facesBack = (rev: number) => invoke<void>("faces_back", { rev });

/** Everyone with a name, and the keys of the photos they are in. */
export const facesNamed = () => invoke<(Who & { keys: string[] })[]>("faces_named");

export const newPerson = (name: string) => invoke<string>("life_person_new", { name });
export const setTag = (line: number, raw: string, tag: string) => invoke<string>("life_person_tag", { line, raw, tag });
export const saveNote = (name: string, text: string, since: number) => invoke<number>("life_person_note", { name, text, since });
export const addGift = (name: string, text: string, done = false, at?: number) => invoke<void>("life_gift_add", { name, text, done, at });
export const setGift = (name: string, text: string, to: { new?: string; done?: boolean }) => invoke<void>("life_gift_set", { name, text, ...to });
export const removeGift = (name: string, text: string) => invoke<void>("life_gift_remove", { name, text });
