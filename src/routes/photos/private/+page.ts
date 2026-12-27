// Private photos have no name in the menu. Search opens them here: Photos asks for the PIN.
import { redirect } from "@sveltejs/kit";

export const load = () => redirect(308, "/photos?show=private");
