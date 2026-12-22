import { redirect } from "next/navigation";
import { LECONS } from "@/lib/visite";

export default function Visite() {
  redirect(`/visite/${LECONS[0].id}`);
}
