import { useSessions, useDeleteSession, type Session, type SessionHealth } from '@/api'
import { PageHeader, EmptyState } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Badge, Button } from '@/components/ui'
import { Users, RefreshCw, Trash2, Clock, FolderOpen } from 'lucide-react'
import { formatRelativeTime } from '@/lib/utils'

const healthColors: Record<SessionHealth, 'success' | 'warning' | 'error'> = {
  healthy: 'success',
  stale: 'warning',
  dead: 'error',
}

export function SessionsPage() {
  const { data: sessions, isLoading, error, refetch, isFetching } = useSessions()
  const deleteSession = useDeleteSession()

  if (isLoading) {
    return (
      <div className="p-6">
        <PageHeader title="Sessions" description="Active Claude Code sessions" />
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {[1, 2, 3].map((i) => (
            <Card key={i} className="animate-pulse">
              <CardHeader>
                <div className="h-5 w-32 rounded bg-neutral-200 dark:bg-neutral-800" />
              </CardHeader>
              <CardContent>
                <div className="space-y-2">
                  <div className="h-4 w-full rounded bg-neutral-200 dark:bg-neutral-800" />
                  <div className="h-4 w-2/3 rounded bg-neutral-200 dark:bg-neutral-800" />
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      </div>
    )
  }

  if (error) {
    return (
      <div className="p-6">
        <PageHeader title="Sessions" description="Active Claude Code sessions" />
        <Card className="border-error">
          <CardContent className="py-4">
            <p className="text-error">Failed to load sessions: {error.message}</p>
            <Button variant="outline" className="mt-4" onClick={() => refetch()}>
              <RefreshCw className="mr-2 h-4 w-4" />
              Retry
            </Button>
          </CardContent>
        </Card>
      </div>
    )
  }

  return (
    <div className="p-6">
      <PageHeader
        title="Sessions"
        description="Active Claude Code sessions"
        actions={
          <Button variant="outline" onClick={() => refetch()} disabled={isFetching}>
            <RefreshCw className={`mr-2 h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
            Refresh
          </Button>
        }
      />

      {!sessions || sessions.length === 0 ? (
        <EmptyState
          icon={Users}
          title="No sessions found"
          description="No Claude Code sessions are currently registered. Start a session with 'gibraltar-code session register'."
        />
      ) : (
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {sessions.map((session) => (
            <SessionCard
              key={session.id}
              session={session}
              onDelete={() => deleteSession.mutate(session.id)}
              isDeleting={deleteSession.isPending}
            />
          ))}
        </div>
      )}
    </div>
  )
}

interface SessionCardProps {
  session: Session
  onDelete: () => void
  isDeleting: boolean
}

function SessionCard({ session, onDelete, isDeleting }: SessionCardProps) {
  return (
    <Card>
      <CardHeader className="flex flex-row items-start justify-between pb-2">
        <div className="flex items-center gap-2">
          <CardTitle className="text-base">{session.name}</CardTitle>
          <Badge variant={healthColors[session.health]}>{session.health}</Badge>
        </div>
        <Button
          variant="ghost"
          size="icon"
          onClick={onDelete}
          disabled={isDeleting}
          className="h-8 w-8 text-neutral-500 hover:text-error"
        >
          <Trash2 className="h-4 w-4" />
        </Button>
      </CardHeader>
      <CardContent>
        <div className="space-y-2 text-sm">
          <div className="flex items-center gap-2 text-neutral-500">
            <FolderOpen className="h-4 w-4" />
            <span className="truncate" title={session.project_dir}>
              {session.project_dir}
            </span>
          </div>
          <div className="flex items-center gap-2 text-neutral-500">
            <Clock className="h-4 w-4" />
            <span>Last heartbeat: {formatRelativeTime(session.last_heartbeat)}</span>
          </div>
          {session.capabilities && session.capabilities.length > 0 && (
            <div className="flex flex-wrap gap-1 pt-2">
              {session.capabilities.map((cap) => (
                <Badge key={cap} variant="secondary" className="text-xs">
                  {cap}
                </Badge>
              ))}
            </div>
          )}
        </div>
      </CardContent>
    </Card>
  )
}
