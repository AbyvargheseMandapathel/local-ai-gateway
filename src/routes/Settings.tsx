import { useQuery } from "@tanstack/react-query";
import { api } from "../api/client";
import { Card } from "../components/Card";

export default function Settings() {
  const health = useQuery({ queryKey: ["health"], queryFn: api.health });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-xl font-semibold text-neutral-100">Settings</h1>

      <Card title="Gateway">
        <div className="flex flex-col gap-1 text-sm text-neutral-400">
          <p>Endpoint: http://127.0.0.1:4823</p>
          <p>
            Status:{" "}
            <span className={health.data?.status === "ok" ? "text-emerald-400" : "text-rose-400"}>
              {health.data?.status ?? "unknown"}
            </span>
          </p>
        </div>
      </Card>

      <Card title="Vault">
        <p className="text-sm text-neutral-500">
          Passphrase-protected secret vault not yet enabled. Provider API keys are currently stored
          unencrypted in the local SQLite database — do not use production keys until AES-GCM-256
          encryption lands.
        </p>
      </Card>
    </div>
  );
}
