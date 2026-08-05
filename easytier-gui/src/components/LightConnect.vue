<script setup lang="ts">
import type { Api } from 'easytier-frontend-lib'
import { NetworkTypes, Utils } from 'easytier-frontend-lib'
import { useToast } from 'primevue'
import { loadLastNetworkInstanceId, saveLastNetworkInstanceId } from '~/composables/config'

const props = defineProps<{
  api: Api.RemoteClient
  clientRunning: boolean
}>()

const emit = defineEmits<{
  openFull: []
  runningChange: [running: boolean, networkName: string, detail: string]
}>()

const { t } = useI18n()
const toast = useToast()

const config = ref<NetworkTypes.NetworkConfig>(NetworkTypes.DEFAULT_NETWORK_CONFIG())
const busy = ref(false)
const networkRunning = ref(false)
const statusDetail = ref('')
const virtualIp = ref('')
const peerCount = ref(0)
const errorMsg = ref('')
const loaded = ref(false)

async function loadConfig() {
  if (!props.clientRunning) {
    loaded.value = false
    return
  }
  try {
    const ids = await props.api.list_network_instance_ids()
    const allIds = [
      ...(ids.running_inst_ids ?? []).map(Utils.UuidToStr),
      ...(ids.disabled_inst_ids ?? []).map(Utils.UuidToStr),
    ]
    const lastId = loadLastNetworkInstanceId()
    const pickId = (lastId && allIds.includes(lastId))
      ? lastId
      : (allIds[0] ?? undefined)

    if (pickId) {
      config.value = await props.api.get_network_config(pickId)
      saveLastNetworkInstanceId(pickId)
      networkRunning.value = (ids.running_inst_ids ?? [])
        .map(Utils.UuidToStr)
        .includes(pickId)
    }
    else {
      config.value = NetworkTypes.DEFAULT_NETWORK_CONFIG()
      networkRunning.value = false
    }
    loaded.value = true
    await refreshStatus()
  }
  catch (e) {
    console.error('LightConnect loadConfig failed', e)
    loaded.value = true
  }
}

async function refreshStatus() {
  if (!props.clientRunning || !config.value.instance_id) {
    networkRunning.value = false
    virtualIp.value = ''
    peerCount.value = 0
    errorMsg.value = ''
    statusDetail.value = t('light.disconnected')
    emitRunning()
    return
  }

  try {
    const ids = await props.api.list_network_instance_ids()
    const runningIds = (ids.running_inst_ids ?? []).map(Utils.UuidToStr)
    networkRunning.value = runningIds.includes(config.value.instance_id)

    if (!networkRunning.value) {
      virtualIp.value = ''
      peerCount.value = 0
      errorMsg.value = ''
      statusDetail.value = t('light.disconnected')
      emitRunning()
      return
    }

    const info = await props.api.get_network_info(config.value.instance_id)
    if (!info) {
      statusDetail.value = t('network_running')
      emitRunning()
      return
    }

    errorMsg.value = info.error_msg ?? ''
    virtualIp.value = Utils.ipv4InetToString(info.my_node_info?.virtual_ipv4)
    if (virtualIp.value === 'undefined')
      virtualIp.value = ''
    peerCount.value = info.peers?.length ?? info.peer_route_pairs?.length ?? 0
    statusDetail.value = errorMsg.value
      || [
        virtualIp.value || t('light.no_ip'),
        `${t('peer_count')}: ${peerCount.value}`,
      ].join(' · ')
    emitRunning()
  }
  catch (e) {
    console.error('LightConnect refreshStatus failed', e)
  }
}

function emitRunning() {
  emit('runningChange', networkRunning.value, config.value.network_name || 'easytier', statusDetail.value)
}

async function connect() {
  if (!props.clientRunning || busy.value)
    return
  busy.value = true
  try {
    const cfg = { ...config.value }
    if (!cfg.instance_id)
      cfg.instance_id = NetworkTypes.DEFAULT_NETWORK_CONFIG().instance_id
    cfg.networking_method = NetworkTypes.NetworkingMethod.PublicServer
    cfg.network_secret = cfg.network_secret ?? ''
    cfg.advanced_settings = false

    const ids = await props.api.list_network_instance_ids()
    const disabledIds = (ids.disabled_inst_ids ?? []).map(Utils.UuidToStr)
    if (disabledIds.includes(cfg.instance_id)) {
      await props.api.save_config(cfg)
      await props.api.update_network_instance_state(cfg.instance_id, false)
    }
    else {
      await props.api.run_network(cfg, true)
    }

    saveLastNetworkInstanceId(cfg.instance_id)
    config.value = cfg
    // Keep a local copy for tray / reload consistency with full GUI
    const list: NetworkTypes.NetworkConfig[] = JSON.parse(localStorage.getItem('networkList') || '[]')
    const idx = list.findIndex(n => n.instance_id === cfg.instance_id)
    if (idx >= 0)
      list[idx] = cfg
    else
      list.push(cfg)
    localStorage.setItem('networkList', JSON.stringify(list))

    toast.add({ severity: 'success', summary: t('web.common.success'), detail: t('run_network'), life: 2000 })
    await refreshStatus()
  }
  catch (e: any) {
    console.error(e)
    toast.add({
      severity: 'error',
      summary: t('error'),
      detail: typeof e === 'string' ? e : (e?.message ?? JSON.stringify(e)),
      life: 5000,
    })
  }
  finally {
    busy.value = false
  }
}

async function disconnect() {
  if (!props.clientRunning || busy.value || !config.value.instance_id)
    return
  busy.value = true
  try {
    await props.api.update_network_instance_state(config.value.instance_id, true)
    toast.add({ severity: 'success', summary: t('web.common.success'), detail: t('stop_network'), life: 2000 })
    await refreshStatus()
  }
  catch (e: any) {
    console.error(e)
    toast.add({
      severity: 'error',
      summary: t('error'),
      detail: typeof e === 'string' ? e : (e?.message ?? JSON.stringify(e)),
      life: 5000,
    })
  }
  finally {
    busy.value = false
  }
}

watch(() => props.clientRunning, (v) => {
  if (v)
    loadConfig()
  else
    loaded.value = false
}, { immediate: true })

onMounted(() => {
  const timer = setInterval(() => {
    if (props.clientRunning && loaded.value)
      refreshStatus()
  }, 2000)
  onUnmounted(() => clearInterval(timer))
})

defineExpose({ connect, disconnect, networkRunning, refreshStatus, config })
</script>

<template>
  <div class="light-connect flex flex-col gap-4 p-4">
    <div class="flex items-start justify-between gap-2">
      <div>
        <div class="text-xl font-semibold">
          EasyTier
        </div>
        <div class="text-sm text-secondary mt-1">
          {{ t('light.subtitle') }}
        </div>
      </div>
      <Tag :severity="networkRunning ? 'success' : 'secondary'" :value="networkRunning ? t('network_running') : t('network_stopped')" />
    </div>

    <div v-if="!clientRunning" class="flex flex-col items-center gap-3 py-8 text-center">
      <i class="pi pi-server text-4xl opacity-40" />
      <div>{{ t('client.not_running') }}</div>
    </div>

    <template v-else>
      <div class="flex flex-col gap-3">
        <div class="flex flex-col gap-1">
          <label for="light-network-name">{{ t('network_name') }}</label>
          <InputText
            id="light-network-name"
            v-model="config.network_name"
            :disabled="networkRunning || busy"
          />
        </div>
        <div class="flex flex-col gap-1">
          <label for="light-network-secret">{{ t('network_secret') }}</label>
          <Password
            id="light-network-secret"
            v-model="config.network_secret"
            :feedback="false"
            toggle-mask
            :disabled="networkRunning || busy"
            class="w-full"
          />
        </div>
        <div class="flex flex-col gap-1">
          <label for="light-public-server">{{ t('public_server_url') }}</label>
          <InputText
            id="light-public-server"
            v-model="config.public_server_url"
            :disabled="networkRunning || busy"
          />
        </div>
      </div>

      <div class="status-strip rounded-md px-3 py-2 text-sm">
        <div class="font-medium mb-1">
          {{ t('light.status') }}
        </div>
        <div class="opacity-80 break-all">
          {{ statusDetail || t('light.disconnected') }}
        </div>
        <div v-if="errorMsg" class="text-red-500 mt-1 break-all">
          {{ errorMsg }}
        </div>
      </div>

      <div class="flex gap-2">
        <Button
          v-if="!networkRunning"
          class="flex-1"
          :label="t('light.connect')"
          icon="pi pi-play"
          :loading="busy"
          @click="connect"
        />
        <Button
          v-else
          class="flex-1"
          severity="danger"
          :label="t('light.disconnect')"
          icon="pi pi-stop"
          :loading="busy"
          @click="disconnect"
        />
        <Button
          severity="secondary"
          outlined
          :label="t('light.open_full')"
          icon="pi pi-window-maximize"
          @click="emit('openFull')"
        />
      </div>
    </template>
  </div>
</template>

<style scoped>
.status-strip {
  background: color-mix(in srgb, var(--p-content-border-color, #ccc) 35%, transparent);
}
.text-secondary {
  opacity: 0.7;
}
</style>
