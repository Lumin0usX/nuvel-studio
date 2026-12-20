// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 Lumin0usX

import QtQuick
import QtQuick.Controls
import QtWebEngine

ApplicationWindow {
    id: studio
    width: 1240
    height: 780
    minimumWidth: 780
    minimumHeight: 640
    visible: true
    title: "NÜVEL Studio"
    color: "#0d1016"

    readonly property string localAddress: "__NUVEL_LOCAL_ADDRESS__"
    readonly property string localOrigin: localAddress.split("#")[0]

    WebEngineView {
        anchors.fill: parent
        url: studio.localAddress
        onNavigationRequested: function(request) {
            if (!request.url.toString().startsWith(studio.localOrigin))
                request.reject()
        }
        onNewWindowRequested: function(request) {
            // The local UI delegates external links to the Rust app.
        }
    }
}
