"use client";

import { useEffect } from "react";
import { useNavigate } from "@tanstack/react-router";

export function DropTrap() {
  const navigate = useNavigate();

  useEffect(() => {
    window.history.pushState({ dropTrap: true }, "", "/drop");

    const onPopState = () => {
      window.history.pushState({ dropTrap: true }, "", "/drop");
      void navigate({ to: "/drop", replace: true });
    };

    window.addEventListener("popstate", onPopState);
    return () => window.removeEventListener("popstate", onPopState);
  }, [navigate]);

  return null;
}