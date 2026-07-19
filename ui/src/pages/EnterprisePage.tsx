import { useState } from 'react'
import { useEnterpriseInfo, useTriggerSync, useRegisterTrial } from '@/api'
import { PageHeader } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Badge, Button, Input, Alert, AlertTitle, AlertDescription } from '@/components/ui'
import { RefreshCw, Shield, Users, Check, Clock, Mail } from 'lucide-react'
import { formatRelativeTime } from '@/lib/utils'

export function EnterprisePage() {
  return (
    <div className="p-6">
      <PageHeader
        title="Enterprise"
        description="License management and synchronization"
      />

      <div className="grid gap-6 lg:grid-cols-2">
        <LicenseCard />
        <SyncCard />
      </div>
    </div>
  )
}

function LicenseCard() {
  const { data: info, isLoading, error, refetch, isFetching } = useEnterpriseInfo()
  const [showRegister, setShowRegister] = useState(false)

  if (isLoading) {
    return (
      <Card className="animate-pulse">
        <CardHeader>
          <CardTitle>License</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="h-40 rounded bg-neutral-200 dark:bg-neutral-800" />
        </CardContent>
      </Card>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardHeader>
          <CardTitle>License</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-error">Failed to load license info: {error.message}</p>
          <Button variant="outline" className="mt-4" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-4 w-4" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!info) return null

  const licenseColors = {
    trial: 'warning',
    team: 'default',
    enterprise: 'success',
  } as const

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between pb-2">
        <CardTitle className="flex items-center gap-2">
          <Shield className="h-5 w-5" />
          License
        </CardTitle>
        <Button variant="ghost" size="icon" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
        </Button>
      </CardHeader>
      <CardContent>
        {info.licensed ? (
          <div className="space-y-4">
            <div className="flex items-center gap-2">
              <Badge variant={licenseColors[info.license_type || 'trial']}>
                {info.license_type?.toUpperCase() || 'LICENSED'}
              </Badge>
              {info.expires_at && (
                <span className="text-sm text-neutral-500">
                  Expires: {new Date(info.expires_at).toLocaleDateString()}
                </span>
              )}
            </div>

            {info.seats_total && (
              <div className="flex items-center gap-3 rounded-lg bg-neutral-50 p-3 dark:bg-neutral-800">
                <Users className="h-5 w-5 text-neutral-500" />
                <div>
                  <p className="text-xs text-neutral-500">Seats</p>
                  <p className="font-medium">
                    {info.seats_used} / {info.seats_total} used
                  </p>
                </div>
                <div className="ml-auto h-2 w-24 rounded-full bg-neutral-200 dark:bg-neutral-700">
                  <div
                    className="h-2 rounded-full bg-primary-500"
                    style={{
                      width: `${Math.min((info.seats_used || 0) / (info.seats_total || 1) * 100, 100)}%`,
                    }}
                  />
                </div>
              </div>
            )}

            <div>
              <p className="mb-2 text-sm font-medium">Features</p>
              <div className="flex flex-wrap gap-2">
                {info.features.map((feature) => (
                  <Badge key={feature} variant="secondary" className="text-xs">
                    <Check className="mr-1 h-3 w-3" />
                    {feature}
                  </Badge>
                ))}
              </div>
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            <Alert variant="info">
              <AlertTitle>No License</AlertTitle>
              <AlertDescription>
                You are using the free version of Gibraltar-Code. Upgrade to Enterprise for advanced features.
              </AlertDescription>
            </Alert>

            {showRegister ? (
              <RegisterTrialForm onClose={() => setShowRegister(false)} />
            ) : (
              <Button onClick={() => setShowRegister(true)} className="w-full">
                <Mail className="mr-2 h-4 w-4" />
                Start Free Trial
              </Button>
            )}
          </div>
        )}
      </CardContent>
    </Card>
  )
}

function RegisterTrialForm({ onClose }: { onClose: () => void }) {
  const registerTrial = useRegisterTrial()
  const [email, setEmail] = useState('')

  const handleSubmit = async () => {
    if (!email.trim()) return
    await registerTrial.mutateAsync(email.trim())
    onClose()
  }

  return (
    <div className="space-y-3 rounded-lg border border-neutral-200 p-4 dark:border-neutral-800">
      <div>
        <label className="mb-1 block text-sm font-medium">Email</label>
        <Input
          type="email"
          value={email}
          onChange={(e) => setEmail(e.target.value)}
          placeholder="your@email.com"
        />
      </div>
      <div className="flex gap-2">
        <Button variant="outline" onClick={onClose} className="flex-1">
          Cancel
        </Button>
        <Button
          onClick={handleSubmit}
          disabled={!email.trim() || registerTrial.isPending}
          loading={registerTrial.isPending}
          className="flex-1"
        >
          Register
        </Button>
      </div>
    </div>
  )
}

function SyncCard() {
  const { data: info } = useEnterpriseInfo()
  const triggerSync = useTriggerSync()

  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <RefreshCw className="h-5 w-5" />
          Synchronization
        </CardTitle>
      </CardHeader>
      <CardContent className="space-y-4">
        <div className="flex items-center gap-3 rounded-lg bg-neutral-50 p-3 dark:bg-neutral-800">
          <Clock className="h-5 w-5 text-neutral-500" />
          <div>
            <p className="text-xs text-neutral-500">Last Sync</p>
            <p className="font-medium">
              {info?.last_sync ? formatRelativeTime(info.last_sync) : 'Never'}
            </p>
          </div>
        </div>

        <Button
          onClick={() => triggerSync.mutate()}
          disabled={triggerSync.isPending || !info?.licensed}
          loading={triggerSync.isPending}
          className="w-full"
        >
          <RefreshCw className="mr-2 h-4 w-4" />
          Sync Now
        </Button>

        {!info?.licensed && (
          <p className="text-center text-xs text-neutral-500">
            Synchronization requires an active license
          </p>
        )}

        {triggerSync.isSuccess && (
          <Alert variant="success">
            <AlertDescription>Sync completed successfully</AlertDescription>
          </Alert>
        )}

        {triggerSync.isError && (
          <Alert variant="error">
            <AlertDescription>
              Sync failed: {triggerSync.error.message}
            </AlertDescription>
          </Alert>
        )}
      </CardContent>
    </Card>
  )
}
