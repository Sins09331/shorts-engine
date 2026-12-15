package ai.capy.shorts

object Engine {
    init {
        System.loadLibrary("engine")
    }

    external fun dispatch(cmd: String, payload: String): String
}
