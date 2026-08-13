import { Toaster as Sonner } from "sonner"
import { useUIStore } from "@/stores/ui"

function Toaster() {
  const theme = useUIStore((state) => state.theme)

  return (
    <Sonner
      theme={theme}
      position="bottom-right"
      toastOptions={{
        style: {
          background: "var(--bg-elevated)",
          border: "1px solid var(--border)",
          color: "var(--text-primary)",
        },
      }}
    />
  )
}

export { Toaster }
