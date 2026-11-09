"use client";

import type { ComponentProps } from "react";

import { signalerTelechargement } from "@/lib/compteurTelechargements";
import type { Plateforme } from "@/lib/data/plateformes";

/** Lien direct vers l'installateur d'une plateforme, signalé au compteur au clic. */
export function LienTelechargement({
  plateforme,
  ...props
}: { plateforme: Plateforme } & Omit<ComponentProps<"a">, "href" | "onClick">) {
  return (
    <a
      {...props}
      href={plateforme.href}
      onClick={() => signalerTelechargement(plateforme.cle)}
    />
  );
}
