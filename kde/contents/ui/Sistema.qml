import QtQuick
import org.kde.ksysguard.sensors as Sensors

QtObject {
    property bool activo: false
    property bool gpu: false
    readonly property var cpu: sensorCpu.value
    readonly property var usada: sensorUsada.value
    readonly property var total: sensorTotal.value
    readonly property var usoGpu: sensorGpu.value

    property Sensors.Sensor sensorCpu: Sensors.Sensor { sensorId: "cpu/all/usage"; enabled: activo; updateRateLimit: 2000 }
    property Sensors.Sensor sensorUsada: Sensors.Sensor { sensorId: "memory/physical/used"; enabled: activo; updateRateLimit: 2000 }
    property Sensors.Sensor sensorTotal: Sensors.Sensor { sensorId: "memory/physical/total"; enabled: activo }
    property Sensors.Sensor sensorGpu: Sensors.Sensor { sensorId: "gpu/all/usage"; enabled: activo && gpu; updateRateLimit: 2000 }
}
