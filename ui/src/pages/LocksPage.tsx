import { useLocks, useBarriers, type Lock, type Barrier } from '@/api'
import { PageHeader, EmptyState } from '@/components'
import { Card, CardContent, Badge, Button } from '@/components/ui'
import { Lock as LockIcon, Users, RefreshCw, Clock, User } from 'lucide-react'
import { formatRelativeTime } from '@/lib/utils'

export function LocksPage() {
  return (
    <div className="p-6">
      <PageHeader
        title="Locks & Barriers"
        description="Resource locks and synchronization barriers"
      />

      <div className="grid gap-6 lg:grid-cols-2">
        <div>
          <h2 className="mb-4 text-lg font-semibold">Active Locks</h2>
          <LocksList />
        </div>
        <div>
          <h2 className="mb-4 text-lg font-semibold">Barriers</h2>
          <BarriersList />
        </div>
      </div>
    </div>
  )
}

function LocksList() {
  const { data: locks, isLoading, error, refetch, isFetching } = useLocks()

  if (isLoading) {
    return (
      <div className="space-y-3">
        {[1, 2].map((i) => (
          <Card key={i} className="animate-pulse">
            <CardContent className="py-3">
              <div className="h-4 w-32 rounded bg-neutral-200 dark:bg-neutral-800" />
              <div className="mt-2 h-3 w-24 rounded bg-neutral-200 dark:bg-neutral-800" />
            </CardContent>
          </Card>
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardContent className="py-4">
          <p className="text-sm text-error">Failed to load locks: {error.message}</p>
          <Button variant="outline" size="sm" className="mt-3" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-3 w-3" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!locks || locks.length === 0) {
    return (
      <EmptyState
        icon={LockIcon}
        title="No active locks"
        description="No resources are currently locked."
        className="py-8"
      />
    )
  }

  return (
    <div className="space-y-3">
      <div className="flex justify-end">
        <Button variant="ghost" size="sm" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`mr-2 h-3 w-3 ${isFetching ? 'animate-spin' : ''}`} />
          Refresh
        </Button>
      </div>
      {locks.map((lock) => (
        <LockCard key={lock.resource} lock={lock} />
      ))}
    </div>
  )
}

function LockCard({ lock }: { lock: Lock }) {
  // Check if lock expires within 60 seconds
  const expiresAt = lock.expires_at ? new Date(lock.expires_at) : null
  const isExpiringSoon = expiresAt ? formatRelativeTime(expiresAt).includes('just now') || formatRelativeTime(expiresAt).includes('1m ago') : false

  return (
    <Card className={isExpiringSoon ? 'border-warning' : ''}>
      <CardContent className="py-3">
        <div className="flex items-start justify-between">
          <div className="flex items-center gap-2">
            <LockIcon className="h-4 w-4 text-primary-500" />
            <span className="font-medium">{lock.resource}</span>
            {isExpiringSoon && <Badge variant="warning">Expiring soon</Badge>}
          </div>
        </div>
        <div className="mt-2 flex items-center gap-4 text-xs text-neutral-500">
          <span className="flex items-center gap-1">
            <User className="h-3 w-3" />
            {lock.holder}
          </span>
          <span className="flex items-center gap-1">
            <Clock className="h-3 w-3" />
            {formatRelativeTime(lock.acquired_at)}
          </span>
          {lock.expires_at && (
            <span>Expires: {formatRelativeTime(lock.expires_at)}</span>
          )}
        </div>
      </CardContent>
    </Card>
  )
}

function BarriersList() {
  const { data: barriers, isLoading, error, refetch, isFetching } = useBarriers()

  if (isLoading) {
    return (
      <div className="space-y-3">
        {[1, 2].map((i) => (
          <Card key={i} className="animate-pulse">
            <CardContent className="py-3">
              <div className="h-4 w-32 rounded bg-neutral-200 dark:bg-neutral-800" />
              <div className="mt-2 h-3 w-24 rounded bg-neutral-200 dark:bg-neutral-800" />
            </CardContent>
          </Card>
        ))}
      </div>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardContent className="py-4">
          <p className="text-sm text-error">Failed to load barriers: {error.message}</p>
          <Button variant="outline" size="sm" className="mt-3" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-3 w-3" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!barriers || barriers.length === 0) {
    return (
      <EmptyState
        icon={Users}
        title="No barriers"
        description="No synchronization barriers are currently active."
        className="py-8"
      />
    )
  }

  return (
    <div className="space-y-3">
      <div className="flex justify-end">
        <Button variant="ghost" size="sm" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`mr-2 h-3 w-3 ${isFetching ? 'animate-spin' : ''}`} />
          Refresh
        </Button>
      </div>
      {barriers.map((barrier) => (
        <BarrierCard key={barrier.name} barrier={barrier} />
      ))}
    </div>
  )
}

function BarrierCard({ barrier }: { barrier: Barrier }) {
  const progress = (barrier.current_count / barrier.required_count) * 100
  const isComplete = barrier.current_count >= barrier.required_count

  return (
    <Card className={isComplete ? 'border-success' : ''}>
      <CardContent className="py-3">
        <div className="flex items-start justify-between">
          <div className="flex items-center gap-2">
            <Users className="h-4 w-4 text-primary-500" />
            <span className="font-medium">{barrier.name}</span>
            {isComplete && <Badge variant="success">Complete</Badge>}
          </div>
          <span className="text-sm font-medium">
            {barrier.current_count} / {barrier.required_count}
          </span>
        </div>
        <div className="mt-2">
          <div className="h-2 w-full rounded-full bg-neutral-200 dark:bg-neutral-800">
            <div
              className="h-2 rounded-full bg-primary-500 transition-all"
              style={{ width: `${Math.min(progress, 100)}%` }}
            />
          </div>
        </div>
        {barrier.participants.length > 0 && (
          <div className="mt-2 flex flex-wrap gap-1">
            {barrier.participants.map((p) => (
              <Badge key={p} variant="secondary" className="text-xs">
                {p}
              </Badge>
            ))}
          </div>
        )}
        <div className="mt-2 text-xs text-neutral-500">
          <Clock className="mr-1 inline h-3 w-3" />
          Created {formatRelativeTime(barrier.created_at)}
        </div>
      </CardContent>
    </Card>
  )
}
