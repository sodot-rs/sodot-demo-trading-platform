"use client";
import { useAuthContext } from "../context/AuthContext";
import SessionTimeoutModal from "./SessionTimeoutModal";

export default function SessionTimeoutModalWrapper() {
  const { sessionTimedOut } = useAuthContext();
  return <SessionTimeoutModal open={sessionTimedOut} />;
}
