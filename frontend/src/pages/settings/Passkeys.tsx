import { Button } from "@/components/Buttons"
import { FormErrorHandler } from "@/components/FormErrorHandler"
import { Loader } from "@/components/Loader"
import { formatDistanceToNow } from "@/date"
import { getDeviceName } from "@/pages/settings/deviceName"
import { formatPasskeyError, supportsPasskeys } from "@/passkey"
import { usePasskeyCreate } from "@/queries/usePasskeyCreate"
import { usePasskeyDelete } from "@/queries/usePasskeyDelete"
import { usePasskeyList } from "@/queries/usePasskeyList"
import { ResponseFromUse } from "@/queries/useQueryUtilTypes"
import { toast } from "@/toast"

type IPasskey = ResponseFromUse<typeof usePasskeyList>[number]

function Passkey({ passkey }: { passkey: IPasskey }) {
  const passkeyDelete = usePasskeyDelete()
  return (
    <li className="flex items-center justify-between gap-2 px-3 py-2">
      <div>
        <div>{getDeviceName(passkey.device) ?? "Passkey"}</div>
        <div className="text-sm text-[--color-text-muted]">
          Added {formatDistanceToNow(new Date(passkey.created))}
          {" · "}
          {passkey.last_used != null
            ? `Last used ${formatDistanceToNow(new Date(passkey.last_used))}`
            : "Never used"}
        </div>
      </div>
      <Button
        size="small"
        aria-label="Remove passkey"
        loading={passkeyDelete.isPending}
        onClick={() => {
          passkeyDelete.mutate(
            { passkeyId: passkey.id },
            {
              onError: () => {
                toast.error("problem removing passkey")
              },
            },
          )
        }}
      >
        Remove
      </Button>
    </li>
  )
}

function PasskeyList() {
  const passkeys = usePasskeyList()

  if (passkeys.isPending) {
    return <Loader />
  }
  if (passkeys.isError) {
    return (
      <div className="text-[--color-text-muted]">Failure fetching passkeys</div>
    )
  }
  if (passkeys.data.length === 0) {
    return (
      <div className="text-[--color-text-muted]">
        Add a passkey to log in with your fingerprint, face, or screen lock.
      </div>
    )
  }
  return (
    <ul className="divide-x-0 divide-y divide-solid divide-[--color-border] rounded-md border border-solid border-[--color-border]">
      {passkeys.data.map((passkey) => (
        <Passkey key={passkey.id} passkey={passkey} />
      ))}
    </ul>
  )
}

export function Passkeys() {
  const passkeyCreate = usePasskeyCreate()
  return (
    <div className="flex flex-col">
      <div className="flex items-center justify-between">
        <label className="text-xl font-bold">Passkeys</label>
        {supportsPasskeys() && (
          <Button
            size="small"
            className="mb-2"
            loading={passkeyCreate.isPending}
            onClick={() => {
              passkeyCreate.mutate()
            }}
          >
            Add Passkey
          </Button>
        )}
      </div>
      <PasskeyList />
      <FormErrorHandler error={formatPasskeyError(passkeyCreate.error)} />
    </div>
  )
}
