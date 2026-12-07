import {
  MockHandler,
  MockApiHandlerRequest,
  MockApiHandlerResponse,
  setJSON,
} from "@gisst/vite-mock-api";

const replaysHandler: MockHandler = {
  path: "/replays/00000000-0000-0000-0000-000000000001",
  handler: (_req: MockApiHandlerRequest, res: MockApiHandlerResponse) => {
    setJSON(res, {
      replay_id: "00000000-0000-0000-0000-000000000001",
      replay_name: "replay a",
      replay_description: "a description",
      instance_id: "10000000-0000-0000-0000-000000000001",
      creator_id: "20000000-0000-0000-0000-000000000001",
      replay_forked_from: null,
      file_id: "30000000-0000-0000-0000-000000000001",
      created_on: new Date(8.64e15),
      hidden: false,
      video_id: "40000000-0000-0000-0000-000000000001",
    });
  },
};

const instanceHandler: MockHandler = {
  path: "/instances/10000000-0000-0000-0000-000000000001",
  handler: (_req: MockApiHandlerRequest, res: MockApiHandlerResponse) => {
    setJSON(res, {
      work: {
        work_platform: "Nintendo Entertainment System",
        work_name: "work a",
        work_version: "0.1",
        work_id: "50000000-0000-0000-0000-000000000001",
      },
      info: {
        instance_id: "10000000-0000-0000-0000-000000000001",
        work_id: "50000000-0000-0000-0000-000000000001",
        environment_id: "60000000-0000-0000-0000-000000000001",
        instance_config: {},
        created_on: new Date(8.64e15),
        derived_from_instance: null,
        derived_from_state: null,
      },
      environment: {
        enviroment_id: "60000000-0000-0000-0000-000000000001",
        environment_name: "work a environment",
        environment_platform: "Nintendo Entertainment System",
        environment_framework: "retroarch",
        environment_core_name: "fceumm",
        environment_core_version: "some_hash",
        environment_derived_from: null,
        environment_config: {},
        created_on: new Date(8.64e15),
      },
      objects: [
        {
          object_id: "70000000-0000-0000-0000-000000000001",
          object_role: "content",
          object_role_index: 0,
          file_hash: "some_hash",
          file_filename: "game.nes",
          file_source_path: "",
          file_dest_path: "",
        },
      ],
    });
  },
};

export default [replaysHandler, instanceHandler];
