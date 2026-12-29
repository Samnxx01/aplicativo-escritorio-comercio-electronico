import { useEffect, useState } from "react";
import type { StatusRepository } from "../interfaces/statusRepository";
import { readStatus, type DesktopStatus } from "../services/readStatus";

type View =
  | { phase: "loading" | "error" }
  | { phase: "loaded"; status: DesktopStatus };

export function useStatus(repository: StatusRepository) {
  const [view, setView] = useState<View>({ phase: "loading" });
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let active = true;
    readStatus(repository).then(
      (status) => active && setView({ phase: "loaded", status }),
      () => active && setView({ phase: "error" }),
    );
    return () => { active = false; };
  }, [repository, attempt]);

  function refresh() {
    setView({ phase: "loading" });
    setAttempt((current) => current + 1);
  }

  return { view, refresh };
}
