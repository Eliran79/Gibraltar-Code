import { useSystemStatus, useHealthCheck } from '@/api'
import { PageHeader } from '@/components'
import { Card, CardContent, CardHeader, CardTitle, Badge, Button } from '@/components/ui'
import { Activity, RefreshCw, CheckCircle, XCircle, Clock, Users, MessageSquare, ListTodo, FolderOpen, Server } from 'lucide-react'

export function StatusPage() {
  return (
    <div className="p-6">
      <PageHeader
        title="System Status"
        description="Monitor system health and metrics"
      />

      <div className="grid gap-6 lg:grid-cols-3">
        <div className="lg:col-span-2">
          <SystemStatusCard />
        </div>
        <div>
          <HealthCheckCard />
        </div>
      </div>

      <div className="mt-6">
        <MetricsGrid />
      </div>
    </div>
  )
}

function SystemStatusCard() {
  const { data: status, isLoading, error, refetch, isFetching } = useSystemStatus()

  if (isLoading) {
    return (
      <Card className="animate-pulse">
        <CardHeader>
          <CardTitle>System Status</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="h-32 rounded bg-neutral-200 dark:bg-neutral-800" />
        </CardContent>
      </Card>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardHeader>
          <CardTitle>System Status</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-error">Failed to load status: {error.message}</p>
          <Button variant="outline" className="mt-4" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-4 w-4" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!status) return null

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between pb-2">
        <CardTitle className="flex items-center gap-2">
          <Server className="h-5 w-5" />
          System Status
        </CardTitle>
        <div className="flex items-center gap-2">
          <Badge variant={status.healthy ? 'success' : 'error'}>
            {status.healthy ? 'Healthy' : 'Unhealthy'}
          </Badge>
          <Button variant="ghost" size="icon" onClick={() => refetch()} disabled={isFetching}>
            <RefreshCw className={`h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
          </Button>
        </div>
      </CardHeader>
      <CardContent>
        <div className="grid gap-4 sm:grid-cols-2">
          <StatusItem icon={Activity} label="Version" value={status.version} />
          <StatusItem icon={Clock} label="Uptime" value={formatUptime(status.uptime_seconds)} />
          <StatusItem icon={Users} label="Sessions" value={status.session_count.toString()} />
          <StatusItem icon={MessageSquare} label="Messages" value={status.message_count.toString()} />
          <StatusItem icon={ListTodo} label="Tasks" value={status.task_count.toString()} />
          <StatusItem icon={FolderOpen} label="Storage" value={status.storage_path} />
        </div>
      </CardContent>
    </Card>
  )
}

function StatusItem({ icon: Icon, label, value }: { icon: typeof Activity; label: string; value: string }) {
  return (
    <div className="flex items-center gap-3 rounded-lg bg-neutral-50 p-3 dark:bg-neutral-800">
      <Icon className="h-5 w-5 text-neutral-500" />
      <div>
        <p className="text-xs text-neutral-500">{label}</p>
        <p className="font-medium">{value}</p>
      </div>
    </div>
  )
}

function HealthCheckCard() {
  const { data: health, isLoading, error, refetch, isFetching } = useHealthCheck()

  if (isLoading) {
    return (
      <Card className="animate-pulse">
        <CardHeader>
          <CardTitle>Health Checks</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="h-32 rounded bg-neutral-200 dark:bg-neutral-800" />
        </CardContent>
      </Card>
    )
  }

  if (error) {
    return (
      <Card className="border-error">
        <CardHeader>
          <CardTitle>Health Checks</CardTitle>
        </CardHeader>
        <CardContent>
          <p className="text-sm text-error">Failed to load health: {error.message}</p>
          <Button variant="outline" size="sm" className="mt-3" onClick={() => refetch()}>
            <RefreshCw className="mr-2 h-3 w-3" />
            Retry
          </Button>
        </CardContent>
      </Card>
    )
  }

  if (!health) return null

  const statusColors = {
    ok: 'success',
    degraded: 'warning',
    error: 'error',
  } as const

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between pb-2">
        <CardTitle className="text-base">Health Checks</CardTitle>
        <Button variant="ghost" size="icon" onClick={() => refetch()} disabled={isFetching}>
          <RefreshCw className={`h-4 w-4 ${isFetching ? 'animate-spin' : ''}`} />
        </Button>
      </CardHeader>
      <CardContent>
        <div className="mb-4 flex items-center gap-2">
          <Badge variant={statusColors[health.status]} className="text-xs">
            {health.status.toUpperCase()}
          </Badge>
        </div>
        <div className="space-y-2">
          {Object.entries(health.checks).map(([name, check]) => (
            <div key={name} className="flex items-center justify-between rounded-lg bg-neutral-50 px-3 py-2 dark:bg-neutral-800">
              <span className="text-sm">{name}</span>
              {check.status === 'ok' ? (
                <CheckCircle className="h-4 w-4 text-success" />
              ) : (
                <XCircle className="h-4 w-4 text-error" />
              )}
            </div>
          ))}
        </div>
      </CardContent>
    </Card>
  )
}

function MetricsGrid() {
  const { data: status } = useSystemStatus()

  const metrics = [
    { label: 'Active Sessions', value: status?.session_count ?? 0, icon: Users, color: 'text-blue-500' },
    { label: 'Total Messages', value: status?.message_count ?? 0, icon: MessageSquare, color: 'text-green-500' },
    { label: 'Pending Tasks', value: status?.task_count ?? 0, icon: ListTodo, color: 'text-yellow-500' },
  ]

  return (
    <div className="grid gap-4 sm:grid-cols-3">
      {metrics.map((metric) => (
        <Card key={metric.label}>
          <CardContent className="flex items-center gap-4 p-4">
            <div className={`rounded-lg bg-neutral-100 p-3 dark:bg-neutral-800 ${metric.color}`}>
              <metric.icon className="h-6 w-6" />
            </div>
            <div>
              <p className="text-2xl font-bold">{metric.value}</p>
              <p className="text-sm text-neutral-500">{metric.label}</p>
            </div>
          </CardContent>
        </Card>
      ))}
    </div>
  )
}

function formatUptime(seconds: number): string {
  const days = Math.floor(seconds / 86400)
  const hours = Math.floor((seconds % 86400) / 3600)
  const mins = Math.floor((seconds % 3600) / 60)

  if (days > 0) return `${days}d ${hours}h`
  if (hours > 0) return `${hours}h ${mins}m`
  return `${mins}m`
}
